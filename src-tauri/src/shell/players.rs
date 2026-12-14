//! Une el proveedor GSMTC con el gestor de sesiones y la máquina de estados de la isla, y emite
//! `players-changed` e `island-state` a las ventanas solo cuando lo visible cambia.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager};

use crate::ipc::{ISLAND_STATE, PLAYERS_CHANGED};
use crate::providers::smtc::{self, now_ms};
use crate::providers::{CommandError, PlayerCommand, PlayerProvider, ProviderEvent};
use crate::services::island_state::{
    ActiveSession, IslandState, IslandStateMachine, IslandStatus, Observation,
};
use crate::services::session_manager::{PlayersSnapshot, SessionManager};
use crate::shell::{AppState, visualizer};

#[derive(Default)]
pub struct Players {
    manager: Mutex<SessionManager>,
    last: Mutex<Option<PlayersSnapshot>>,
    provider: OnceLock<Box<dyn PlayerProvider>>,
    /// GSMTC no respondió al arrancar (estado "error de integración").
    unavailable: AtomicBool,
    island: Mutex<IslandStateMachine>,
    last_island: Mutex<Option<IslandStatus>>,
}

impl Players {
    pub fn start(app: &AppHandle) {
        let handle = app.clone();
        let provider = smtc::start(move |event| on_event(&handle, event));
        if app
            .state::<Players>()
            .provider
            .set(Box::new(provider))
            .is_err()
        {
            log::warn!("el proveedor de reproductores ya estaba iniciado");
        }
    }

    pub fn snapshot(&self, app: &AppHandle) -> PlayersSnapshot {
        let policy = app.state::<AppState>().settings.get().players;
        lock(&self.manager).snapshot(&policy)
    }

    pub fn command(&self, id: &str, command: PlayerCommand) -> Result<(), CommandError> {
        self.provider
            .get()
            .ok_or(CommandError::Unavailable)?
            .command(id, command)
    }

    pub fn artwork(&self, id: &str) -> Option<String> {
        self.provider.get()?.artwork(id)
    }

    pub fn select(&self, app: &AppHandle, id: Option<&str>) -> bool {
        let ok = lock(&self.manager).select(id);
        if ok {
            emit(app);
        }
        ok
    }

    pub fn app_key(&self, id: &str) -> Option<String> {
        lock(&self.manager).get(id).map(|s| s.app.key.clone())
    }

    pub fn island_status(&self) -> IslandStatus {
        lock(&self.island).status(now_ms())
    }

    /// Aviso de otro módulo (búsqueda, actualizaciones, voz). Caduca solo (ver `emit`).
    #[allow(dead_code)] // F8 (búsqueda) y F10 (actualizaciones) lo usarán.
    pub fn notify(&self, app: &AppHandle, state: IslandState, detail: Option<String>) {
        if lock(&self.island).notify(state, detail, now_ms()) {
            emit(app);
        }
    }
}

fn on_event(app: &AppHandle, event: ProviderEvent) -> Option<Duration> {
    let players = app.state::<Players>();
    let now = now_ms();
    let next = {
        let mut manager = lock(&players.manager);
        match event {
            ProviderEvent::Upsert(snapshot) => manager.upsert(*snapshot, now),
            ProviderEvent::Gone(id) => manager.mark_gone(&id, now),
            ProviderEvent::Tick => {}
            ProviderEvent::Unavailable(reason) => {
                log::error!("reproductores no disponibles: {reason}");
                players.unavailable.store(true, Ordering::Relaxed);
            }
        }
        manager.purge(now);
        manager.next_deadline(now)
    };
    let island = publish(app);
    next.into_iter()
        .chain(island)
        .min()
        .map(|ms| Duration::from_millis(ms.max(10)))
}

/// Emite sesiones y estado de la isla si cambiaron (selección, política o un aviso externo).
/// Fuera de los eventos del proveedor nadie despertaría al vencer un aviso: un hilo dormido
/// vuelve a publicar en ese momento (solo mientras haya un aviso o una espera vigente).
pub fn emit(app: &AppHandle) {
    let Some(ms) = publish(app) else { return };
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(ms + 10));
        emit(&app);
    });
}

/// Publica si algo cambió. Devuelve en cuántos ms vence el aviso o la espera de la isla.
fn publish(app: &AppHandle) -> Option<u64> {
    let players = app.state::<Players>();
    let now = now_ms();
    let snapshot = players.snapshot(app);

    let (status, deadline) = {
        let mut island = lock(&players.island);
        island.observe(observation(&players, &snapshot, now), now);
        (island.status(now), island.next_deadline(now))
    };
    {
        let mut last = lock(&players.last_island);
        if last.as_ref() != Some(&status) {
            if let Err(e) = app.emit(ISLAND_STATE, &status) {
                log::warn!("no se pudo emitir {ISLAND_STATE}: {e}");
            }
            *last = Some(status);
        }
    }

    let mut last = lock(&players.last);
    if last.as_ref() != Some(&snapshot) {
        if let Err(e) = app.emit(PLAYERS_CHANGED, &snapshot) {
            log::warn!("no se pudo emitir {PLAYERS_CHANGED}: {e}");
        }
        *last = Some(snapshot);
    }
    drop(last);
    // Reproductor elegido, estado o configuración: el visualizador decide si captura.
    visualizer::refresh(app);
    deadline
}

fn observation(players: &Players, snapshot: &PlayersSnapshot, now: u64) -> Observation {
    let active = snapshot
        .active_id
        .as_ref()
        .and_then(|id| snapshot.sessions.iter().find(|s| &s.id == id))
        .map(|s| ActiveSession::from_snapshot(s, now));
    Observation {
        available: !players.unavailable.load(Ordering::Relaxed),
        active,
        session_ids: snapshot.sessions.iter().map(|s| s.id.clone()).collect(),
    }
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
