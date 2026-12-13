//! Máquina de estados de la isla (RF-EST, `docs/FLOW.md` §1). Lógica pura: recibe observaciones del
//! gestor de sesiones y avisos de otros módulos, y decide qué estado muestra la isla.
//!
//! - **Estado base** (persistente): sin reproductor, conectando, reproduciendo, en pausa, error de
//!   integración o reproductor incompatible. Sale solo de la observación.
//! - **Aviso** (transitorio): reproductor detectado, finalizado, búsqueda, micrófono, actualización.
//!   Dura unos segundos, no se apilan (el nuevo sustituye al anterior) y después se vuelve al base.
//!
//! Nunca pone temporizadores propios: `next_deadline` dice cuándo despertar para que caduque un aviso.

use serde::Serialize;
use ts_rs::TS;

use crate::providers::{PlaybackStatus, SessionSnapshot};

/// Un reproductor sin metadatos ni estado útil se da por conectado tras este tiempo.
pub const CONNECT_TIMEOUT_MS: u64 = 5_000;
/// Posición a menos de esto del final cuenta como "canción terminada".
pub const END_MARGIN_MS: u64 = 2_000;
/// Al arrancar, las sesiones que ya existían llegan una a una: no se anuncian como nuevas.
pub const STARTUP_QUIET_MS: u64 = 3_000;
/// Una sesión se anuncia como "detectada" si pasa a ser la activa poco después de aparecer.
pub const DETECT_WINDOW_MS: u64 = 15_000;

// Búsqueda (F8), actualizaciones (F10) y voz (V1.x) emitirán sus avisos con `Players::notify`;
// hasta entonces solo las pruebas construyen esas variantes.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum IslandState {
    NoPlayer,
    PlayerDetected,
    Connecting,
    Playing,
    Paused,
    Ended,
    Searching,
    SearchOpened,
    SearchNoResults,
    /// V1.x (voz).
    MicActive,
    IntegrationError,
    IncompatiblePlayer,
    UpdateAvailable,
}

impl IslandState {
    /// Cuánto dura como aviso; `None` si es un estado base.
    pub fn notice_ms(self) -> Option<u64> {
        match self {
            Self::PlayerDetected => Some(2_500),
            Self::Ended => Some(3_000),
            Self::SearchOpened | Self::SearchNoResults => Some(3_000),
            Self::UpdateAvailable => Some(4_000),
            // Se cierra con el resultado; el límite evita quedarse colgado si no llega.
            Self::Searching => Some(10_000),
            Self::MicActive => Some(30_000),
            _ => None,
        }
    }
}

/// Lo que ve la interfaz (evento `island-state`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct IslandStatus {
    /// Estado visible: el aviso si hay uno vigente, si no el base.
    pub state: IslandState,
    /// Estado base debajo del aviso.
    pub base: IslandState,
    /// Dato del aviso: id de la sesión detectada o servicio de destino de la búsqueda.
    pub detail: Option<String>,
    /// Cambia con cada aviso nuevo (para volver a anunciarlo aunque se repita el estado).
    pub seq: u32,
}

/// Sesión activa tal como la necesita la máquina.
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveSession {
    pub id: String,
    pub status: PlaybackStatus,
    pub has_metadata: bool,
    pub has_controls: bool,
    /// La posición informada está al final de la pista.
    pub near_end: bool,
    /// Si suena: instante (ms Unix) en que terminaría la pista según el último progreso.
    pub ends_at: Option<u64>,
}

impl ActiveSession {
    /// `now` en ms Unix, para saber si la posición interpolada está al final.
    pub fn from_snapshot(s: &SessionSnapshot, now: u64) -> Self {
        let caps = s.capabilities;
        let near_end = s.timeline.is_some_and(|t| {
            let elapsed = if s.status == PlaybackStatus::Playing {
                (now.saturating_sub(t.updated_at_ms) as f64 * t.rate.max(0.0)) as u64
            } else {
                0
            };
            t.duration_ms > END_MARGIN_MS
                && t.position_ms.saturating_add(elapsed) + END_MARGIN_MS >= t.duration_ms
        });
        let ends_at = s.timeline.and_then(|t| {
            (s.status == PlaybackStatus::Playing && t.rate > 0.0 && t.duration_ms > 0).then(|| {
                let left = t.duration_ms.saturating_sub(t.position_ms) as f64 / t.rate;
                t.updated_at_ms.saturating_add(left as u64)
            })
        });
        Self {
            id: s.id.clone(),
            status: s.status,
            has_metadata: !s.title.trim().is_empty(),
            has_controls: caps.play || caps.pause || caps.toggle || caps.next || caps.previous,
            near_end,
            ends_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Observation {
    /// Los controles multimedia de Windows respondieron.
    pub available: bool,
    pub active: Option<ActiveSession>,
    /// Todas las sesiones vivas (para distinguir una sesión nueva de una que ya estaba).
    pub session_ids: Vec<String>,
}

#[derive(Debug, Clone)]
struct Notice {
    state: IslandState,
    detail: Option<String>,
    until: u64,
}

#[derive(Debug, Default)]
pub struct IslandStateMachine {
    /// Fin del silencio de arranque; `None` antes de la primera observación.
    quiet_until: Option<u64>,
    base: Option<IslandState>,
    active: Option<ActiveSession>,
    /// Cuándo apareció cada sesión viva.
    first_seen: Vec<(String, u64)>,
    /// Sesiones que ya fueron la activa (se anuncian una sola vez).
    announced: Vec<String>,
    /// Desde cuándo la sesión activa está esperando metadatos/estado.
    connecting_since: Option<(String, u64)>,
    notice: Option<Notice>,
    seq: u32,
}

impl IslandStateMachine {
    /// Aplica una observación. Devuelve `true` si cambió lo que ve la interfaz.
    pub fn observe(&mut self, obs: Observation, now: u64) -> bool {
        let before = self.status(now);
        let base = self.base_for(&obs, now);
        let prev_active = self.active.take();
        let quiet_until = *self.quiet_until.get_or_insert(now + STARTUP_QUIET_MS);
        let started = now >= quiet_until;

        self.first_seen
            .retain(|(id, _)| obs.session_ids.contains(id));
        self.announced.retain(|id| obs.session_ids.contains(id));
        for id in &obs.session_ids {
            if !self.first_seen.iter().any(|(known, _)| known == id) {
                self.first_seen.push((id.clone(), now));
            }
        }

        // Una sesión nueva pasa a ser la activa por primera vez: "reproductor detectado". Una que
        // lleva tiempo abierta (p. ej. al elegirla a mano) no se anuncia.
        if let Some(a) = &obs.active
            && !self.announced.contains(&a.id)
        {
            self.announced.push(a.id.clone());
            let recent = self
                .first_seen
                .iter()
                .any(|(id, t)| id == &a.id && now <= t + DETECT_WINDOW_MS);
            if started && recent && base != IslandState::IncompatiblePlayer {
                self.set_notice(IslandState::PlayerDetected, Some(a.id.clone()), now);
            }
        }

        // La misma sesión sonaba y se detiene al final de la pista: "finalizado".
        if let (Some(prev), Some(cur)) = (&prev_active, &obs.active)
            && prev.id == cur.id
            && prev.status == PlaybackStatus::Playing
            && (matches!(cur.status, PlaybackStatus::Stopped | PlaybackStatus::Closed)
                || (cur.status == PlaybackStatus::Paused
                    && (cur.near_end || prev.ends_at.is_some_and(|e| now + END_MARGIN_MS >= e))))
        {
            self.set_notice(IslandState::Ended, None, now);
        }
        // Un aviso de sesión pierde sentido si la integración falla o no queda reproductor.
        if matches!(base, IslandState::IntegrationError | IslandState::NoPlayer)
            && self.notice.as_ref().is_some_and(|n| {
                matches!(n.state, IslandState::PlayerDetected | IslandState::Ended)
            })
        {
            self.notice = None;
        }

        self.base = Some(base);
        self.active = obs.active;
        self.status(now) != before
    }

    /// Aviso de otro módulo (búsqueda F8, actualizaciones F10, voz V1.x). Ignora estados base.
    pub fn notify(&mut self, state: IslandState, detail: Option<String>, now: u64) -> bool {
        if state.notice_ms().is_none() {
            return false;
        }
        self.set_notice(state, detail, now);
        true
    }

    /// Cierra el aviso vigente si es `state` (p. ej. el micrófono se suelta).
    #[allow(dead_code)] // Voz (V1.x) y búsqueda (F8).
    pub fn dismiss(&mut self, state: IslandState) -> bool {
        if self.notice.as_ref().is_some_and(|n| n.state == state) {
            self.notice = None;
            return true;
        }
        false
    }

    pub fn status(&self, now: u64) -> IslandStatus {
        let base = self.base.unwrap_or(IslandState::NoPlayer);
        match self.notice.as_ref().filter(|n| now < n.until) {
            Some(n) => IslandStatus {
                state: n.state,
                base,
                detail: n.detail.clone(),
                seq: self.seq,
            },
            None => IslandStatus {
                state: base,
                base,
                detail: None,
                seq: self.seq,
            },
        }
    }

    /// Milisegundos hasta que caduque el aviso o termine la espera de conexión.
    pub fn next_deadline(&self, now: u64) -> Option<u64> {
        let notice = self
            .notice
            .as_ref()
            .filter(|n| now < n.until)
            .map(|n| n.until - now);
        let connect = self
            .connecting_since
            .as_ref()
            .filter(|_| self.base == Some(IslandState::Connecting))
            .map(|(_, t)| (t + CONNECT_TIMEOUT_MS).saturating_sub(now));
        notice.into_iter().chain(connect).min()
    }

    fn set_notice(&mut self, state: IslandState, detail: Option<String>, now: u64) {
        let ms = state.notice_ms().unwrap_or(0);
        self.seq = self.seq.wrapping_add(1);
        self.notice = Some(Notice {
            state,
            detail,
            until: now + ms,
        });
    }

    fn base_for(&mut self, obs: &Observation, now: u64) -> IslandState {
        if !obs.available {
            self.connecting_since = None;
            return IslandState::IntegrationError;
        }
        let Some(a) = &obs.active else {
            self.connecting_since = None;
            return IslandState::NoPlayer;
        };
        let waiting = matches!(a.status, PlaybackStatus::Opened | PlaybackStatus::Changing)
            || (!a.has_metadata && !a.has_controls);
        if waiting {
            let since = match &self.connecting_since {
                Some((id, t)) if *id == a.id => *t,
                _ => {
                    self.connecting_since = Some((a.id.clone(), now));
                    now
                }
            };
            if now < since + CONNECT_TIMEOUT_MS {
                return IslandState::Connecting;
            }
        } else {
            self.connecting_since = None;
        }
        // Tras la espera: si no publica controles, no se puede manejar desde la isla.
        if !a.has_controls {
            return IslandState::IncompatiblePlayer;
        }
        if a.status == PlaybackStatus::Playing {
            IslandState::Playing
        } else {
            IslandState::Paused
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(id: &str, status: PlaybackStatus) -> ActiveSession {
        ActiveSession {
            id: id.into(),
            status,
            has_metadata: true,
            has_controls: true,
            near_end: false,
            ends_at: None,
        }
    }

    fn obs(active: Option<ActiveSession>) -> Observation {
        let session_ids = active.iter().map(|a| a.id.clone()).collect();
        Observation {
            available: true,
            active,
            session_ids,
        }
    }

    fn state(m: &IslandStateMachine, now: u64) -> IslandState {
        m.status(now).state
    }

    /// Una máquina ya arrancada (pasado el silencio inicial) sin reproductor.
    fn started_machine() -> IslandStateMachine {
        let mut m = IslandStateMachine::default();
        m.observe(obs(None), 0);
        m
    }
    const T: u64 = STARTUP_QUIET_MS;

    #[test]
    fn starts_without_player_and_no_notice_for_sessions_present_at_startup() {
        let mut m = IslandStateMachine::default();
        assert_eq!(state(&m, 0), IslandState::NoPlayer);
        m.observe(obs(None), 0);
        // Las sesiones existentes llegan poco después del arranque.
        m.observe(obs(Some(session("a", PlaybackStatus::Playing))), 400);
        assert_eq!(state(&m, 400), IslandState::Playing);
        assert_eq!(m.next_deadline(400), None);
    }

    #[test]
    fn new_session_shows_detected_then_returns_to_base() {
        let mut m = started_machine();
        assert!(m.observe(obs(Some(session("a", PlaybackStatus::Paused))), T + 100));
        let s = m.status(T + 100);
        assert_eq!(s.state, IslandState::PlayerDetected);
        assert_eq!(s.base, IslandState::Paused);
        assert_eq!(s.detail.as_deref(), Some("a"));
        assert_eq!(m.next_deadline(T + 100), Some(2_500));
        assert_eq!(state(&m, T + 2_600), IslandState::Paused);
    }

    #[test]
    fn new_session_that_becomes_active_later_is_announced_once() {
        let mut m = started_machine();
        let mut o = obs(Some(session("a", PlaybackStatus::Paused)));
        m.observe(o.clone(), 100);
        // "b" aparece sin sonar (la activa sigue siendo "a") y empieza a sonar después.
        o.session_ids = vec!["a".into(), "b".into()];
        m.observe(o.clone(), T + 100);
        assert_eq!(state(&m, T + 100), IslandState::Paused);
        o.active = Some(session("b", PlaybackStatus::Playing));
        m.observe(o.clone(), T + 2_000);
        assert_eq!(state(&m, T + 2_000), IslandState::PlayerDetected);
        // Volver a "a" y otra vez a "b" no repite el aviso.
        o.active = Some(session("a", PlaybackStatus::Paused));
        m.observe(o.clone(), T + 9_000);
        o.active = Some(session("b", PlaybackStatus::Playing));
        m.observe(o, T + 9_500);
        assert_eq!(state(&m, T + 9_500), IslandState::Playing);
    }

    #[test]
    fn switching_to_a_long_open_session_is_not_announced() {
        let mut m = started_machine();
        let mut o = obs(Some(session("a", PlaybackStatus::Playing)));
        o.session_ids = vec!["a".into(), "b".into()];
        m.observe(o.clone(), 100);
        o.active = Some(session("b", PlaybackStatus::Paused));
        m.observe(o, 100 + DETECT_WINDOW_MS + 1);
        assert_eq!(state(&m, 100 + DETECT_WINDOW_MS + 1), IslandState::Paused);
    }

    #[test]
    fn playing_and_paused_follow_the_player() {
        let mut m = IslandStateMachine::default();
        m.observe(obs(Some(session("a", PlaybackStatus::Playing))), 0);
        m.observe(obs(Some(session("a", PlaybackStatus::Paused))), 10);
        assert_eq!(state(&m, 10), IslandState::Paused);
        m.observe(obs(Some(session("a", PlaybackStatus::Playing))), 20);
        assert_eq!(state(&m, 20), IslandState::Playing);
    }

    #[test]
    fn pause_in_the_middle_is_not_ended_but_stop_or_end_of_track_is() {
        let mut m = IslandStateMachine::default();
        m.observe(obs(Some(session("a", PlaybackStatus::Playing))), 0);
        m.observe(obs(Some(session("a", PlaybackStatus::Paused))), 10);
        assert_eq!(state(&m, 10), IslandState::Paused);

        m.observe(obs(Some(session("a", PlaybackStatus::Playing))), 20);
        let mut ended = session("a", PlaybackStatus::Paused);
        ended.near_end = true;
        m.observe(obs(Some(ended)), 30);
        assert_eq!(state(&m, 30), IslandState::Ended);
        assert_eq!(m.status(30).base, IslandState::Paused);
        assert_eq!(state(&m, 3_100), IslandState::Paused);

        m.observe(obs(Some(session("a", PlaybackStatus::Playing))), 4_000);
        m.observe(obs(Some(session("a", PlaybackStatus::Stopped))), 4_010);
        assert_eq!(state(&m, 4_010), IslandState::Ended);

        // Pausa cuando debía terminar la pista (el reproductor no actualizó la posición).
        let mut playing = session("a", PlaybackStatus::Playing);
        playing.ends_at = Some(20_000);
        m.observe(obs(Some(playing)), 10_000);
        m.observe(obs(Some(session("a", PlaybackStatus::Paused))), 19_000);
        assert_eq!(state(&m, 19_000), IslandState::Ended);
    }

    #[test]
    fn ended_then_session_gone_falls_to_no_player() {
        let mut m = IslandStateMachine::default();
        m.observe(obs(Some(session("a", PlaybackStatus::Playing))), 0);
        m.observe(obs(Some(session("a", PlaybackStatus::Stopped))), 10);
        assert_eq!(state(&m, 10), IslandState::Ended);
        m.observe(obs(None), 20);
        assert_eq!(state(&m, 20), IslandState::NoPlayer);
    }

    #[test]
    fn connecting_until_metadata_or_timeout() {
        let mut m = started_machine();
        let mut a = session("a", PlaybackStatus::Opened);
        a.has_metadata = false;
        m.observe(obs(Some(a.clone())), T + 100);
        // El aviso de detección tapa el estado base, que es "conectando".
        assert_eq!(m.status(T + 100).base, IslandState::Connecting);
        assert_eq!(state(&m, T + 2_700), IslandState::Connecting);
        assert_eq!(m.next_deadline(T + 2_700), Some(2_400));
        // Sin novedades tras la espera: deja de conectar.
        m.observe(obs(Some(a.clone())), T + 100 + CONNECT_TIMEOUT_MS);
        assert_eq!(state(&m, T + 100 + CONNECT_TIMEOUT_MS), IslandState::Paused);

        let mut m = IslandStateMachine::default();
        m.observe(obs(Some(a.clone())), 0);
        a.status = PlaybackStatus::Playing;
        a.has_metadata = true;
        m.observe(obs(Some(a)), 50);
        assert_eq!(state(&m, 50), IslandState::Playing);
    }

    #[test]
    fn player_without_controls_is_incompatible() {
        let mut m = IslandStateMachine::default();
        let mut a = session("a", PlaybackStatus::Playing);
        a.has_controls = false;
        m.observe(obs(Some(a)), 0);
        assert_eq!(state(&m, 0), IslandState::IncompatiblePlayer);
    }

    #[test]
    fn unavailable_integration_is_an_error_and_clears_session_notices() {
        let mut m = started_machine();
        m.observe(obs(Some(session("a", PlaybackStatus::Playing))), T + 10);
        assert_eq!(state(&m, T + 10), IslandState::PlayerDetected);
        m.observe(Observation::default(), T + 20);
        assert_eq!(state(&m, T + 20), IslandState::IntegrationError);
    }

    #[test]
    fn external_notices_replace_each_other_and_expire() {
        let mut m = IslandStateMachine::default();
        m.observe(obs(Some(session("a", PlaybackStatus::Playing))), 0);
        assert!(!m.notify(IslandState::Playing, None, 0));
        assert!(m.notify(IslandState::Searching, None, 0));
        assert_eq!(state(&m, 0), IslandState::Searching);
        let seq = m.status(0).seq;
        m.notify(IslandState::SearchOpened, Some("youtubeMusic".into()), 500);
        let s = m.status(500);
        assert_eq!(s.state, IslandState::SearchOpened);
        assert_eq!(s.detail.as_deref(), Some("youtubeMusic"));
        assert_ne!(s.seq, seq);
        assert_eq!(state(&m, 3_600), IslandState::Playing);

        m.notify(IslandState::SearchNoResults, None, 4_000);
        assert_eq!(state(&m, 4_000), IslandState::SearchNoResults);
        m.notify(IslandState::UpdateAvailable, None, 4_100);
        assert_eq!(state(&m, 4_100), IslandState::UpdateAvailable);
        m.notify(IslandState::MicActive, None, 4_200);
        assert_eq!(state(&m, 4_200), IslandState::MicActive);
        assert!(m.dismiss(IslandState::MicActive));
        assert_eq!(state(&m, 4_300), IslandState::Playing);
    }

    #[test]
    fn near_end_uses_interpolated_position() {
        use crate::providers::{Capabilities, Timeline};
        let mut s = SessionSnapshot {
            id: "a".into(),
            app: crate::providers::identity::identify("Spotify.exe").0,
            title: "t".into(),
            artist: String::new(),
            album: None,
            status: PlaybackStatus::Playing,
            timeline: Some(Timeline {
                position_ms: 100_000,
                duration_ms: 200_000,
                updated_at_ms: 1_000,
                rate: 1.0,
            }),
            capabilities: Capabilities::default(),
            has_artwork: false,
            artwork_version: 0,
        };
        assert!(!ActiveSession::from_snapshot(&s, 1_000).near_end);
        assert_eq!(
            ActiveSession::from_snapshot(&s, 1_000).ends_at,
            Some(101_000)
        );
        assert!(ActiveSession::from_snapshot(&s, 99_500).near_end);
        s.status = PlaybackStatus::Paused;
        assert!(!ActiveSession::from_snapshot(&s, 99_500).near_end);
        assert!(!ActiveSession::from_snapshot(&s, 99_500).has_controls);
    }
}
