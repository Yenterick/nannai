use ratatui::{
    buffer::Buffer,
    layout::{Position, Rect},
    style::{Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Padding, Paragraph, Widget},
};

use crate::presentation::theme::color_scheme::ColorScheme;

pub struct MessageInput<'a> {
    input: &'a str,
    waiting: bool,
}

impl<'a> MessageInput<'a> {
    pub fn new(input: &'a str, waiting: bool) -> MessageInput<'a> {
        MessageInput { input, waiting }
    }

    fn visible_text(&self, area: Rect) -> String {
        let width = area.width.saturating_sub(5) as usize;
        let length = self.input.chars().count();

        self.input
            .chars()
            .skip(length.saturating_sub(width))
            .collect()
    }

    pub fn cursor_position(&self, area: Rect) -> Position {
        let offset = self.visible_text(area).chars().count() as u16;

        Position::new(area.x + 2 + offset, area.y + 1)
    }
}

impl Widget for MessageInput<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let (border_color, title, text) = if self.waiting {
            (
                ColorScheme::NEON_VIOLET,
                " nannai is thinking ",
                Line::from("...").italic().fg(ColorScheme::NEON_VIOLET),
            )
        } else if self.input.is_empty() {
            (
                ColorScheme::PREPPY_ROSE,
                " message ",
                Line::from("Write something...")
                    .italic()
                    .fg(ColorScheme::NEON_VIOLET),
            )
        } else {
            (
                ColorScheme::PREPPY_ROSE,
                " message ",
                Line::from(self.visible_text(area)).fg(ColorScheme::DISTINCT_PURPLE),
            )
        };

        Paragraph::new(text)
            .block(
                Block::bordered()
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(border_color))
                    .title(Line::from(title).bold().fg(border_color))
                    .padding(Padding::horizontal(1)),
            )
            .bg(ColorScheme::POWER_OUTAGE)
            .render(area, buf);
    }
}
