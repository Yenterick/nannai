use uuid::Uuid;

use crate::{
    domain::models::message::Message, presentation::state::chat_history_state::ChatHistoryState,
};

pub enum ChatEntry {
    Message(Message),
    Error(String),
}

pub struct AppState {
    pub chat_id: Uuid,
    pub turn_index: u32,
    pub entries: Vec<ChatEntry>,
    pub input: String,
    pub waiting: bool,
    pub chat_history_state: ChatHistoryState,
}

impl AppState {
    pub fn new() -> AppState {
        AppState {
            chat_id: Uuid::nil(),
            turn_index: 0,
            entries: Vec::new(),
            input: String::new(),
            waiting: false,
            chat_history_state: ChatHistoryState::new(),
        }
    }
}
