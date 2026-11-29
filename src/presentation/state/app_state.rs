use crate::{
    domain::models::message::Message, presentation::state::chat_history_state::ChatHistoryState,
};

pub struct AppState {
    pub messages: Vec<Message>,
    pub input: String,
    pub waiting: bool,
    pub chat_history_state: ChatHistoryState,
}

impl AppState {
    pub fn new() -> AppState {
        AppState {
            messages: Vec::new(),
            input: String::new(),
            waiting: false,
            chat_history_state: ChatHistoryState::new(),
        }
    }
}
