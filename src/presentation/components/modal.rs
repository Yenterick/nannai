use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Flex, Layout, Position, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Padding, Paragraph, Widget},
};

use crate::presentation::{
    components::chat_list::truncate, state::app_state::Modal, theme::color_scheme::ColorScheme,
};

pub const MAX_CHAT_TITLE: usize = 80;

/// Centered popup for creating or deleting a chat.
pub struct ModalView<'a> {
    modal: &'a Modal,
}

impl<'a> ModalView<'a> {
    pub fn new(modal: &'a Modal) -> Self {
        Self { modal }
    }

    pub fn area(&self, frame_area: Rect) -> Rect {
        let width = frame_area.width.saturating_sub(4).min(66);
        let [area] = Layout::horizontal([Constraint::Length(width)])
            .flex(Flex::Center)
            .areas(frame_area);
        let [area] = Layout::vertical([Constraint::Length(8)])
            .flex(Flex::Center)
            .areas(area);
        area
    }

    fn input_width(area: Rect) -> usize {
        area.width.saturating_sub(4) as usize
    }

    /// Cursor position inside the name field, if this modal has one.
    pub fn cursor_position(&self, area: Rect) -> Option<Position> {
        match self.modal {
            Modal::NewChat { name } => {
                let visible = name.chars().count().min(Self::input_width(area).saturating_sub(1));
                Some(Position::new(area.x + 2 + visible as u16, area.y + 3))
            }
            Modal::ConfirmDelete { .. } => None,
        }
    }
}

fn key_hint<'a>(key: &'a str, label: &'a str) -> Vec<Span<'a>> {
    vec![
        Span::from(format!(" {key} ")).fg(ColorScheme::DISTINCT_PURPLE),
        Span::from(format!("{label} "))
            .bold()
            .fg(ColorScheme::DARK_RIFT)
            .bg(ColorScheme::NEON_VIOLET),
    ]
}

impl Widget for ModalView<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Clear.render(area, buf);

        let (title, color) = match self.modal {
            Modal::NewChat { .. } => (" new chat ", ColorScheme::PREPPY_ROSE),
            Modal::ConfirmDelete { .. } => (" delete chat ", ColorScheme::TRUE_CRIMSON),
        };

        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(color))
            .title(Line::from(title).bold().fg(color))
            .padding(Padding::horizontal(1))
            .bg(ColorScheme::POWER_OUTAGE);
        let inner = block.inner(area);
        block.render(area, buf);

        let [label_area, input_area, _, hints_area] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .vertical_margin(1)
        .areas(inner);

        let width = Self::input_width(area);

        match self.modal {
            Modal::NewChat { name } => {
                Line::from("Name")
                    .fg(ColorScheme::DISTINCT_PURPLE)
                    .render(label_area, buf);

                let field = if name.is_empty() {
                    Line::from("New chat").italic().fg(ColorScheme::NEON_VIOLET)
                } else {
                    let len = name.chars().count();
                    let visible: String = name
                        .chars()
                        .skip(len.saturating_sub(width.saturating_sub(1)))
                        .collect();
                    Line::from(visible).fg(ColorScheme::PREPPY_ROSE)
                };
                buf.set_style(input_area, Style::default().bg(ColorScheme::DARK_RIFT));
                field.render(input_area, buf);

                let mut spans = key_hint("↵", "create");
                spans.extend(key_hint("esc", "cancel"));
                Line::from(spans)
                    .alignment(Alignment::Right)
                    .render(hints_area, buf);
            }
            Modal::ConfirmDelete { chat } => {
                Line::from(vec![
                    Span::from("Delete ").fg(ColorScheme::DISTINCT_PURPLE),
                    Span::from(truncate(&chat.title, width.saturating_sub(16)))
                        .bold()
                        .fg(ColorScheme::PREPPY_ROSE),
                    Span::from("?").fg(ColorScheme::DISTINCT_PURPLE),
                ])
                .render(label_area, buf);
                Paragraph::new(Line::from(truncate(
                    &format!("{} and all its messages", chat.id),
                    width,
                )))
                .fg(ColorScheme::NEON_VIOLET)
                .render(input_area, buf);

                let mut spans = key_hint("y", "delete");
                spans.extend(key_hint("n", "cancel"));
                Line::from(spans)
                    .alignment(Alignment::Right)
                    .render(hints_area, buf);
            }
        }
    }
}
