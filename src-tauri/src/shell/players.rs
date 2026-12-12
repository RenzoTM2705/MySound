//! Une el proveedor GSMTC con el gestor de sesiones y emite `players-changed` a las ventanas
//! solo cuando el estado visible cambia.

use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager};

use crate::ipc::PLAYERS_CHANGED;
use crate::providers::smtc::{self, now_ms};
use crate::providers::{CommandError, PlayerCommand, PlayerProvider, ProviderEvent};
use crate::services::session_manager::{PlayersSnapshot, SessionManager};
use crate::shell::AppState;

#[derive(Default)]
pub struct Players {
    manager: Mutex<SessionManager>,
    last: Mutex<Option<PlayersSnapshot>>,
    provider: OnceLock<Box<dyn PlayerProvider>>,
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
                log::error!("reproductores no disponibles: {reason}")
            }
        }
        manager.purge(now);
        manager.next_deadline(now)
    };
    emit(app);
    next.map(|ms| Duration::from_millis(ms.max(10)))
}

/// Emite el estado si cambió desde la última vez (también al cambiar la política de selección).
pub fn emit(app: &AppHandle) {
    let players = app.state::<Players>();
    let snapshot = players.snapshot(app);
    let mut last = lock(&players.last);
    if last.as_ref() == Some(&snapshot) {
        return;
    }
    if let Err(e) = app.emit(PLAYERS_CHANGED, &snapshot) {
        log::warn!("no se pudo emitir {PLAYERS_CHANGED}: {e}");
    }
    *last = Some(snapshot);
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}
