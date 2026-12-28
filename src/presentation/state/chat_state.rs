use uuid::Uuid;

use crate::presentation::components::chat_message::ChatMessage;

pub struct ChatState {
    pub input: String,
    pub messages: Vec<ChatMessage>,
    pub chat_id: Uuid,
}

impl ChatState {
    pub fn new() -> Self {
        Self {
            input: String::new(),
            messages: Vec::new(),
            chat_id: Uuid::new_v4(),
        }
    }
}

impl Default for ChatState {
    fn default() -> Self {
        Self::new()
    }
}
