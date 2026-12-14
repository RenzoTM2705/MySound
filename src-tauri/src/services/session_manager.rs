//! Gestor de sesiones (RF-INT-05…10, D-21). Lógica pura: recibe instantáneas y decide qué sesión
//! muestra la isla. Nunca envía órdenes a otras sesiones (RF-INT-09).
//!
//! Reglas:
//! - Selección manual: manda hasta que esa sesión desaparezca (RF-INT-08).
//! - Periodo de gracia ante `Closed` o desaparición (F1-1: Edge y las PWAs pasan por `Closed` al cambiar
//!   de pista): la sesión se conserva `GRACE_MS` y, si vuelve, no se pierde la selección.
//! - Modos automáticos: última que empezó a sonar, prioridad por aplicación o preguntar.

use serde::Serialize;
use ts_rs::TS;

use crate::providers::{PlaybackStatus, SessionSnapshot};
use crate::services::settings::{PlayerSettings, SelectionMode};

pub const GRACE_MS: u64 = 1_500;

#[derive(Debug, Clone)]
struct Entry {
    snapshot: SessionSnapshot,
    first_seen: u64,
    playing_since: Option<u64>,
    last_playing: Option<u64>,
    closing_since: Option<u64>,
}

impl Entry {
    fn is_playing(&self) -> bool {
        self.closing_since.is_none() && self.snapshot.status == PlaybackStatus::Playing
    }
}

#[derive(Debug, Default)]
pub struct SessionManager {
    entries: Vec<Entry>,
    manual: Option<String>,
}

/// Lo que ve la interfaz.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlayersSnapshot {
    pub sessions: Vec<SessionSnapshot>,
    pub active_id: Option<String>,
    /// La sesión activa la eligió el usuario.
    pub manual: bool,
    /// Modo "preguntar" con varias sesiones sonando: la interfaz debe ofrecer elegir.
    pub needs_choice: bool,
}

impl SessionManager {
    pub fn upsert(&mut self, snapshot: SessionSnapshot, now: u64) {
        let playing = snapshot.status == PlaybackStatus::Playing;
        let closed = snapshot.status == PlaybackStatus::Closed;
        match self
            .entries
            .iter_mut()
            .find(|e| e.snapshot.id == snapshot.id)
        {
            Some(e) => {
                let was_playing = e.is_playing();
                e.snapshot = snapshot;
                e.closing_since = if closed {
                    e.closing_since.or(Some(now))
                } else {
                    None
                };
                if playing && !closed {
                    if !was_playing {
                        e.playing_since = Some(now);
                    }
                    e.last_playing = Some(now);
                } else if was_playing {
                    e.last_playing = Some(now);
                }
            }
            None => self.entries.push(Entry {
                snapshot,
                first_seen: now,
                playing_since: playing.then_some(now),
                last_playing: playing.then_some(now),
                closing_since: closed.then_some(now),
            }),
        }
    }

    /// La sesión desapareció de Windows: se conserva durante el periodo de gracia.
    pub fn mark_gone(&mut self, id: &str, now: u64) {
        if let Some(e) = self.entries.iter_mut().find(|e| e.snapshot.id == id) {
            e.closing_since.get_or_insert(now);
        }
    }

    /// Elimina las sesiones cuyo periodo de gracia terminó. Devuelve `true` si cambió algo.
    pub fn purge(&mut self, now: u64) -> bool {
        let before = self.entries.len();
        self.entries
            .retain(|e| e.closing_since.is_none_or(|t| now < t + GRACE_MS));
        if let Some(m) = &self.manual
            && !self.entries.iter().any(|e| &e.snapshot.id == m)
        {
            self.manual = None;
        }
        before != self.entries.len()
    }

    /// Milisegundos hasta el próximo fin de gracia (para despertar sin sondeo continuo).
    pub fn next_deadline(&self, now: u64) -> Option<u64> {
        self.entries
            .iter()
            .filter_map(|e| e.closing_since)
            .map(|t| (t + GRACE_MS).saturating_sub(now))
            .min()
    }

    /// Selección manual (`None` vuelve al modo automático). Devuelve `false` si la sesión no existe.
    pub fn select(&mut self, id: Option<&str>) -> bool {
        match id {
            None => {
                self.manual = None;
                true
            }
            Some(id) if self.entries.iter().any(|e| e.snapshot.id == id) => {
                self.manual = Some(id.to_string());
                true
            }
            Some(_) => false,
        }
    }

    pub fn get(&self, id: &str) -> Option<&SessionSnapshot> {
        self.entries
            .iter()
            .find(|e| e.snapshot.id == id)
            .map(|e| &e.snapshot)
    }

    pub fn snapshot(&self, policy: &PlayerSettings) -> PlayersSnapshot {
        let (active_id, needs_choice) = self.resolve(policy);
        PlayersSnapshot {
            sessions: self.entries.iter().map(|e| e.snapshot.clone()).collect(),
            manual: self.manual.is_some() && active_id == self.manual,
            active_id,
            needs_choice,
        }
    }

    fn resolve(&self, policy: &PlayerSettings) -> (Option<String>, bool) {
        if let Some(m) = &self.manual
            && self.entries.iter().any(|e| &e.snapshot.id == m)
        {
            return (Some(m.clone()), false);
        }
        let playing: Vec<&Entry> = self.entries.iter().filter(|e| e.is_playing()).collect();
        let rank = |e: &Entry| {
            policy
                .priorities
                .iter()
                .position(|p| p.app_id == e.snapshot.app.key)
                .unwrap_or(usize::MAX)
        };
        let by_recent_play = |e: &&Entry| (e.playing_since, e.last_playing, e.first_seen);
        let by_last_activity =
            |e: &&Entry| (e.closing_since.is_none(), e.last_playing, e.first_seen);

        let chosen = match policy.mode {
            SelectionMode::Priority if !playing.is_empty() => playing
                .iter()
                .copied()
                .min_by_key(|e| (rank(e), std::cmp::Reverse(by_recent_play(e)))),
            SelectionMode::Priority => self
                .entries
                .iter()
                .min_by_key(|e| (rank(e), std::cmp::Reverse(by_last_activity(e)))),
            _ if !playing.is_empty() => playing.iter().copied().max_by_key(by_recent_play),
            _ => self.entries.iter().max_by_key(by_last_activity),
        };
        let needs_choice = policy.mode == SelectionMode::Ask && playing.len() >= 2;
        (chosen.map(|e| e.snapshot.id.clone()), needs_choice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::{AppIdentity, Capabilities, identity::AppKind};
    use crate::services::settings::PriorityEntry;

    fn snap(id: &str, status: PlaybackStatus) -> SessionSnapshot {
        SessionSnapshot {
            id: id.into(),
            app: AppIdentity {
                name: Some(id.into()),
                kind: AppKind::Other,
                browser: None,
                key: id.into(),
            },
            title: "t".into(),
            artist: "a".into(),
            album: None,
            status,
            timeline: None,
            capabilities: Capabilities::default(),
            has_artwork: false,
            artwork_version: 0,
        }
    }

    fn policy(mode: SelectionMode, priorities: &[&str]) -> PlayerSettings {
        PlayerSettings {
            mode,
            priorities: priorities
                .iter()
                .map(|p| PriorityEntry {
                    app_id: p.to_string(),
                    name: p.to_string(),
                })
                .collect(),
        }
    }

    fn active(m: &SessionManager, p: &PlayerSettings) -> Option<String> {
        m.snapshot(p).active_id
    }

    use PlaybackStatus::*;

    #[test]
    fn empty_manager_has_no_active_session() {
        let m = SessionManager::default();
        let s = m.snapshot(&PlayerSettings::default());
        assert_eq!(s.active_id, None);
        assert!(s.sessions.is_empty());
    }

    #[test]
    fn last_started_wins_in_default_mode() {
        let mut m = SessionManager::default();
        let p = PlayerSettings::default();
        m.upsert(snap("spotify", Playing), 0);
        m.upsert(snap("chrome", Playing), 10);
        assert_eq!(active(&m, &p).as_deref(), Some("chrome"));
        // Que Spotify reciba un evento mientras sigue sonando no le devuelve el primer puesto.
        m.upsert(snap("spotify", Playing), 20);
        assert_eq!(active(&m, &p).as_deref(), Some("chrome"));
        // Spotify vuelve a empezar a sonar: pasa a ser la última que empezó.
        m.upsert(snap("spotify", Paused), 30);
        m.upsert(snap("spotify", Playing), 40);
        assert_eq!(active(&m, &p).as_deref(), Some("spotify"));
    }

    #[test]
    fn paused_session_stays_active_when_nothing_plays() {
        let mut m = SessionManager::default();
        let p = PlayerSettings::default();
        m.upsert(snap("chrome", Paused), 0);
        m.upsert(snap("spotify", Playing), 5);
        m.upsert(snap("spotify", Paused), 10);
        assert_eq!(active(&m, &p).as_deref(), Some("spotify"));
    }

    #[test]
    fn manual_selection_persists_and_never_pauses_others() {
        let mut m = SessionManager::default();
        let p = PlayerSettings::default();
        m.upsert(snap("spotify", Playing), 0);
        m.upsert(snap("chrome", Playing), 10);
        assert!(m.select(Some("spotify")));
        m.upsert(snap("edge", Playing), 20);
        let s = m.snapshot(&p);
        assert_eq!(s.active_id.as_deref(), Some("spotify"));
        assert!(s.manual);
        // Las demás siguen sonando: el gestor no las toca.
        assert!(s.sessions.iter().filter(|x| x.status == Playing).count() == 3);
    }

    #[test]
    fn manual_selection_ends_when_session_disappears() {
        let mut m = SessionManager::default();
        let p = PlayerSettings::default();
        m.upsert(snap("spotify", Playing), 0);
        m.upsert(snap("chrome", Playing), 10);
        m.select(Some("spotify"));
        m.mark_gone("spotify", 100);
        assert!(!m.purge(100 + GRACE_MS - 1));
        assert_eq!(active(&m, &p).as_deref(), Some("spotify"));
        assert!(m.purge(100 + GRACE_MS));
        assert_eq!(active(&m, &p).as_deref(), Some("chrome"));
        assert!(!m.snapshot(&p).manual);
    }

    #[test]
    fn transient_closed_keeps_selection_when_session_returns() {
        let mut m = SessionManager::default();
        let p = PlayerSettings::default();
        m.upsert(snap("edge", Playing), 0);
        m.upsert(snap("spotify", Paused), 0);
        m.select(Some("edge"));
        m.upsert(snap("edge", Closed), 50);
        assert_eq!(m.next_deadline(50), Some(GRACE_MS));
        m.upsert(snap("edge", Playing), 400);
        assert_eq!(m.next_deadline(400), None);
        assert!(!m.purge(50 + GRACE_MS));
        assert_eq!(active(&m, &p).as_deref(), Some("edge"));
    }

    #[test]
    fn selecting_unknown_session_fails() {
        let mut m = SessionManager::default();
        assert!(!m.select(Some("nope")));
        assert!(m.select(None));
    }

    #[test]
    fn priority_mode_prefers_ranked_playing_session() {
        let mut m = SessionManager::default();
        let p = policy(SelectionMode::Priority, &["spotify", "chrome"]);
        m.upsert(snap("chrome", Playing), 0);
        m.upsert(snap("edge", Playing), 5);
        m.upsert(snap("spotify", Playing), 10);
        assert_eq!(active(&m, &p).as_deref(), Some("spotify"));
        m.upsert(snap("spotify", Paused), 20);
        assert_eq!(active(&m, &p).as_deref(), Some("chrome"));
    }

    #[test]
    fn priority_mode_without_playback_uses_rank() {
        let mut m = SessionManager::default();
        let p = policy(SelectionMode::Priority, &["spotify"]);
        m.upsert(snap("chrome", Paused), 0);
        m.upsert(snap("spotify", Paused), 5);
        assert_eq!(active(&m, &p).as_deref(), Some("spotify"));
    }

    #[test]
    fn ask_mode_flags_choice_with_two_playing() {
        let mut m = SessionManager::default();
        let p = policy(SelectionMode::Ask, &[]);
        m.upsert(snap("spotify", Playing), 0);
        assert!(!m.snapshot(&p).needs_choice);
        m.upsert(snap("chrome", Playing), 10);
        let s = m.snapshot(&p);
        assert!(s.needs_choice);
        assert_eq!(s.active_id.as_deref(), Some("chrome"));
        m.select(Some("spotify"));
        assert!(!m.snapshot(&p).needs_choice);
    }

    #[test]
    fn closing_sessions_rank_below_live_ones() {
        let mut m = SessionManager::default();
        let p = PlayerSettings::default();
        m.upsert(snap("spotify", Paused), 0);
        m.upsert(snap("chrome", Playing), 10);
        m.mark_gone("chrome", 20);
        assert_eq!(active(&m, &p).as_deref(), Some("spotify"));
    }
}
