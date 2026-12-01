use chrono::Local;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    text::{Line, Span},
    widgets::Widget,
};

use crate::{
    domain::models::chat::Chat,
    presentation::{components::chat_list::truncate, theme::color_scheme::ColorScheme},
};

/// Two-line header above the history: chat title, then full UUID and metadata.
pub struct ChatHeader<'a> {
    chat: Option<&'a Chat>,
    message_count: usize,
}

impl<'a> ChatHeader<'a> {
    pub fn new(chat: Option<&'a Chat>, message_count: usize) -> Self {
        Self {
            chat,
            message_count,
        }
    }
}

impl Widget for ChatHeader<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.height < 2 {
            return;
        }
        let width = area.width as usize;
        let title_area = Rect::new(area.x, area.y, area.width, 1);
        let meta_area = Rect::new(area.x, area.y + 1, area.width, 1);

        let Some(chat) = self.chat else {
            Line::from("no chat selected")
                .bold()
                .fg(ColorScheme::DISTINCT_PURPLE)
                .render(title_area, buf);
            Line::from("type a message to start a new one, or press tab to browse")
                .italic()
                .fg(ColorScheme::NEON_VIOLET)
                .render(meta_area, buf);
            return;
        };

        Line::from(truncate(&chat.title, width))
            .bold()
            .fg(ColorScheme::PREPPY_ROSE)
            .render(title_area, buf);

        let messages = match self.message_count {
            1 => "1 message".to_string(),
            n => format!("{n} messages"),
        };
        let created = chat.created_at.with_timezone(&Local).format("%Y-%m-%d %H:%M");

        Line::from(vec![
            Span::from(chat.id.to_string()).fg(ColorScheme::DISTINCT_PURPLE),
            Span::from(format!("  ·  {created}  ·  {messages}")).fg(ColorScheme::NEON_VIOLET),
        ])
        .render(meta_area, buf);
    }
}
