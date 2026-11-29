use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, BorderType, Widget},
};

use crate::presentation::theme::color_scheme::ColorScheme;

pub struct Outline;

impl Widget for Outline {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Block::bordered()
            .border_type(BorderType::Plain)
            .fg(ColorScheme::NEON_VIOLET)
            .title(
                Line::from_iter([Span::from(" NANNAI ")])
                    .bold()
                    .fg(ColorScheme::PREPPY_ROSE)
                    .alignment(Alignment::Right),
            )
            .title_bottom(Line::from_iter([
                Span::from(" ^q "),
                Span::from("exit ")
                    .bold()
                    .fg(ColorScheme::DARK_RIFT)
                    .bg(ColorScheme::NEON_VIOLET),
                Span::from(" ↑ "),
                Span::from("scroll up ")
                    .bold()
                    .fg(ColorScheme::DARK_RIFT)
                    .bg(ColorScheme::NEON_VIOLET),
                Span::from(" ↓ "),
                Span::from("scroll down ")
                    .bold()
                    .fg(ColorScheme::DARK_RIFT)
                    .bg(ColorScheme::NEON_VIOLET),
                Span::from(" ↵ "),
                Span::from("send ")
                    .bold()
                    .fg(ColorScheme::DARK_RIFT)
                    .bg(ColorScheme::NEON_VIOLET),
                Span::from(" "),
            ]))
            .render(area, buf);
    }
}
