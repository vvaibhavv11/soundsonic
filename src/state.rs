use std::{
    collections::HashMap,
    sync::{
        Arc, RwLock,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Instant,
};

use diesel::{
    SqliteConnection,
    r2d2::{ConnectionManager, Pool, PoolError},
};

#[derive(Clone)]
pub struct AppState {
    pub pool: Pool<ConnectionManager<SqliteConnection>>,
    pub admin_sessions: Arc<RwLock<HashMap<String, AdminSession>>>,
    pub admin_events: Arc<RwLock<Vec<AdminEvent>>>,
    pub now_playing: Arc<RwLock<Vec<NowPlayingState>>>,
    pub scanning: Arc<AtomicBool>,
    pub scan_count: Arc<AtomicUsize>,
    pub started_at: Instant,
    pub database_url: Arc<str>,
    pub bind_address: Arc<str>,
}

/// An in-memory record of a user currently playing a song, populated by
/// future stream/scrobble endpoints and consumed by `getNowPlaying`.
#[derive(Clone, Debug)]
pub struct NowPlayingState {
    pub song_id: i32,
    pub username: String,
    pub started_at: Instant,
    pub player_id: i32,
}

#[derive(Clone, Debug)]
pub struct AdminSession {
    pub token: String,
    pub username: String,
    pub email: String,
    pub is_bootstrap: bool,
    pub created_at: Instant,
    pub last_seen: Instant,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdminEventLevel {
    Info,
    Warn,
    Error,
}

#[derive(Clone, Debug)]
pub struct AdminEvent {
    pub at: Instant,
    pub level: AdminEventLevel,
    pub message: String,
}

impl AppState {
    pub fn new(database_url: &str, bind_address: &str) -> Result<Self, PoolError> {
        let manager = ConnectionManager::<SqliteConnection>::new(database_url);
        let pool = Pool::builder().build(manager)?;

        Ok(Self {
            pool,
            admin_sessions: Arc::new(RwLock::new(HashMap::new())),
            admin_events: Arc::new(RwLock::new(Vec::new())),
            now_playing: Arc::new(RwLock::new(Vec::new())),
            scanning: Arc::new(AtomicBool::new(false)),
            scan_count: Arc::new(AtomicUsize::new(0)),
            started_at: Instant::now(),
            database_url: Arc::from(database_url),
            bind_address: Arc::from(bind_address),
        })
    }

    pub fn record_event(&self, level: AdminEventLevel, message: impl Into<String>) {
        let mut events = self
            .admin_events
            .write()
            .expect("admin events lock poisoned");
        events.push(AdminEvent {
            at: Instant::now(),
            level,
            message: message.into(),
        });

        if events.len() > 200 {
            let drain_to = events.len() - 200;
            events.drain(0..drain_to);
        }
    }

    pub fn recent_events(&self, limit: usize) -> Vec<AdminEvent> {
        let events = self
            .admin_events
            .read()
            .expect("admin events lock poisoned");
        events.iter().rev().take(limit).cloned().collect()
    }

    pub fn insert_session(&self, session: AdminSession) {
        let mut sessions = self
            .admin_sessions
            .write()
            .expect("admin sessions lock poisoned");
        sessions.insert(session.token.clone(), session);
    }

    pub fn touch_session(&self, token: &str) -> Option<AdminSession> {
        let mut sessions = self
            .admin_sessions
            .write()
            .expect("admin sessions lock poisoned");
        let session = sessions.get_mut(token)?;
        session.last_seen = Instant::now();
        Some(session.clone())
    }

    pub fn remove_session(&self, token: &str) -> Option<AdminSession> {
        let mut sessions = self
            .admin_sessions
            .write()
            .expect("admin sessions lock poisoned");
        sessions.remove(token)
    }

    pub fn list_sessions(&self) -> Vec<AdminSession> {
        let sessions = self
            .admin_sessions
            .read()
            .expect("admin sessions lock poisoned");
        let mut sessions = sessions.values().cloned().collect::<Vec<_>>();
        sessions.sort_by(|left, right| right.last_seen.cmp(&left.last_seen));
        sessions
    }

    pub fn session_count(&self) -> usize {
        let sessions = self
            .admin_sessions
            .read()
            .expect("admin sessions lock poisoned");
        sessions.len()
    }

    pub fn is_scanning(&self) -> bool {
        self.scanning.load(Ordering::Relaxed)
    }

    pub fn scan_count(&self) -> usize {
        self.scan_count.load(Ordering::Relaxed)
    }
}
