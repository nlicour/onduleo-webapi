use std::{collections::HashMap, sync::{Arc, RwLock}};

use super::models::Session;

pub type SessionState = Arc<SessionStore>;

#[derive(Default)]
pub struct SessionStore {
    data: RwLock<HashMap<String, Session>>,
}

impl SessionStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn list(&self) -> Vec<Session>{
        self.data.read().unwrap().values().cloned().collect()
    }

    pub fn seed(&self, sessions: Vec<Session>) -> usize {
        let mut data = self.data.write().unwrap();
        for session in sessions {
            data.insert(session.id.clone(), session);
        }
        data.len()
    }
}
