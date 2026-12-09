use std::time::Instant;

use uuid::Uuid;

use crate::{
    domain::models::{chat::Chat, message::Message},
    presentation::state::{chat_history_state::ChatHistoryState, chat_list_state::ChatListState},
};

pub enum ChatEntry {
    Message(Message),
    Error(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Sidebar,
    Chat,
}

pub enum Modal {
    NewChat { name: String },
    ConfirmDelete { chat: Chat },
}

pub struct Notice {
    pub text: String,
    pub is_error: bool,
    pub created: Instant,
}

pub struct MessagePaging {
    pub oldest_loaded_page: usize,
    pub loading: bool,
    pub total: usize,
}

impl MessagePaging {
    pub fn has_older(&self) -> bool {
        self.oldest_loaded_page > 1
    }
}

pub struct AppState {
    pub active_chat: Option<Chat>,
    pub entries: Vec<ChatEntry>,
    pub message_paging: MessagePaging,
    pub input: String,
    pub pending_chat: Option<Uuid>,
    pub chat_history_state: ChatHistoryState,
    pub chat_list: ChatListState,
    pub focus: Focus,
    pub modal: Option<Modal>,
    pub notice: Option<Notice>,
}

impl AppState {
    pub fn new() -> AppState {
        AppState {
            active_chat: None,
            entries: Vec::new(),
            message_paging: MessagePaging {
                oldest_loaded_page: 1,
                loading: false,
                total: 0,
            },
            input: String::new(),
            pending_chat: None,
            chat_history_state: ChatHistoryState::new(),
            chat_list: ChatListState::new(),
            focus: Focus::Chat,
            modal: None,
            notice: None,
        }
    }

    pub fn active_chat_id(&self) -> Option<Uuid> {
        self.active_chat.as_ref().map(|chat| chat.id)
    }

    pub fn waiting(&self) -> bool {
        self.pending_chat.is_some() && self.pending_chat == self.active_chat_id()
    }

    pub fn notify(&mut self, text: impl Into<String>) {
        self.notice = Some(Notice {
            text: text.into(),
            is_error: false,
            created: Instant::now(),
        });
    }

    pub fn notify_error(&mut self, text: impl Into<String>) {
        self.notice = Some(Notice {
            text: text.into(),
            is_error: true,
            created: Instant::now(),
        });
    }
}
