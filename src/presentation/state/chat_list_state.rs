use uuid::Uuid;

use crate::domain::models::{chat::Chat, page::total_pages};

pub const CHAT_PAGE_SIZE: usize = 10;

pub struct ChatListState {
    pub chats: Vec<Chat>,
    /// Current page, 1-based.
    pub page: usize,
    pub total: usize,
    pub selected: usize,
    pub loading: bool,
}

impl ChatListState {
    pub fn new() -> Self {
        Self {
            chats: Vec::new(),
            page: 1,
            total: 0,
            selected: 0,
            loading: false,
        }
    }

    pub fn total_pages(&self) -> usize {
        total_pages(self.total, CHAT_PAGE_SIZE)
    }

    pub fn selected_chat(&self) -> Option<&Chat> {
        self.chats.get(self.selected)
    }

    pub fn select_next(&mut self) {
        if !self.chats.is_empty() {
            self.selected = (self.selected + 1).min(self.chats.len() - 1);
        }
    }

    pub fn select_previous(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }

    pub fn select_id(&mut self, id: Uuid) {
        if let Some(index) = self.chats.iter().position(|chat| chat.id == id) {
            self.selected = index;
        }
    }

    pub fn clamp_selection(&mut self) {
        self.selected = self.selected.min(self.chats.len().saturating_sub(1));
    }
}
