use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Paragraph, Widget, Wrap},
};

use crate::presentation::theme::color_scheme::ColorScheme;

pub struct UserMessage {
    content: String,
}

impl UserMessage {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
        }
    }

    pub fn height(&self, width: u16) -> u16 {
        self.paragraph().line_count(width) as u16
    }

    fn paragraph(&self) -> Paragraph<'_> {
        let label = Span::styled("you: ", Style::new().fg(ColorScheme::DISTINCT_PURPLE));
        Paragraph::new(Line::from(vec![label, Span::raw(self.content.as_str())]))
            .wrap(Wrap { trim: false })
    }
}

impl Widget for &UserMessage {
    fn render(self, area: Rect, buf: &mut Buffer) {
        self.paragraph().render(area, buf);
    }
}
