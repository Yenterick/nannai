use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

use crate::presentation::components::{agent_message::AgentMessage, user_message::UserMessage};

pub enum ChatMessage {
    User(UserMessage),
    Agent(AgentMessage),
}

impl ChatMessage {
    pub fn height(&self, width: u16) -> u16 {
        match self {
            Self::User(m) => m.height(width),
            Self::Agent(m) => m.height(width),
        }
    }
}

impl Widget for &ChatMessage {
    fn render(self, area: Rect, buf: &mut Buffer) {
        match self {
            ChatMessage::User(m) => m.render(area, buf),
            ChatMessage::Agent(m) => m.render(area, buf),
        }
    }
}
