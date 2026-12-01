use chrono::Local;
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Padding, Paragraph, Widget},
};
use uuid::Uuid;

use crate::presentation::{
    state::chat_list_state::ChatListState, theme::color_scheme::ColorScheme,
};

/// Paginated sidebar with the stored chats.
pub struct ChatList<'a> {
    state: &'a ChatListState,
    active_chat: Option<Uuid>,
    focused: bool,
}

impl<'a> ChatList<'a> {
    pub fn new(state: &'a ChatListState, active_chat: Option<Uuid>, focused: bool) -> Self {
        Self {
            state,
            active_chat,
            focused,
        }
    }
}

/// Cut `text` to `width` characters, ending with an ellipsis when it does not fit.
pub fn truncate(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_string();
    }
    if width == 0 {
        return String::new();
    }
    let mut cut: String = text.chars().take(width - 1).collect();
    cut.push('…');
    cut
}

impl Widget for ChatList<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let border_color = if self.focused {
            ColorScheme::PREPPY_ROSE
        } else {
            ColorScheme::NEON_VIOLET
        };

        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(border_color))
            .title(Line::from(" chats ").bold().fg(border_color))
            .title_bottom(
                Line::from(format!(
                    " ‹ {}/{} › ",
                    self.state.page,
                    self.state.total_pages()
                ))
                .fg(border_color)
                .alignment(Alignment::Center),
            )
            .padding(Padding::horizontal(1))
            .bg(ColorScheme::POWER_OUTAGE);

        let inner = block.inner(area);
        block.render(area, buf);

        if inner.height == 0 || inner.width == 0 {
            return;
        }

        let [list_area, footer_area] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(inner);

        let total_label = match self.state.total {
            1 => "1 chat".to_string(),
            n => format!("{n} chats"),
        };
        let footer = if self.state.loading {
            "loading...".to_string()
        } else {
            total_label
        };
        Paragraph::new(Line::from(footer).italic())
            .alignment(Alignment::Center)
            .fg(ColorScheme::NEON_VIOLET)
            .render(footer_area, buf);

        if self.state.chats.is_empty() {
            let text = if self.state.loading {
                ""
            } else {
                "no chats yet — press n"
            };
            Paragraph::new(Line::from(text).italic())
                .alignment(Alignment::Center)
                .fg(ColorScheme::NEON_VIOLET)
                .render(
                    Rect::new(list_area.x, list_area.y + list_area.height / 2, list_area.width, 1),
                    buf,
                );
            return;
        }

        let width = list_area.width as usize;
        let mut y = list_area.y;

        for (index, chat) in self.state.chats.iter().enumerate() {
            // Each item takes two lines plus one blank separator.
            if y + 2 > list_area.y + list_area.height {
                break;
            }

            let selected = index == self.state.selected;
            let active = Some(chat.id) == self.active_chat;

            let marker = if active { "● " } else { "  " };
            let title = truncate(&chat.title, width.saturating_sub(2));
            let short_id = chat.id.simple().to_string()[..8].to_string();
            let last_active = chat
                .updated_at
                .with_timezone(&Local)
                .format("%Y-%m-%d %H:%M")
                .to_string();
            let meta = truncate(&format!("{short_id} · {last_active}"), width.saturating_sub(2));

            let (title_color, meta_color, bg) = if selected && self.focused {
                (
                    ColorScheme::DARK_RIFT,
                    ColorScheme::DARK_RIFT,
                    ColorScheme::PREPPY_ROSE,
                )
            } else if selected {
                (
                    ColorScheme::PREPPY_ROSE,
                    ColorScheme::DISTINCT_PURPLE,
                    ColorScheme::NEON_VIOLET,
                )
            } else {
                (
                    ColorScheme::DISTINCT_PURPLE,
                    ColorScheme::NEON_VIOLET,
                    ColorScheme::POWER_OUTAGE,
                )
            };

            let item_area = Rect::new(list_area.x, y, list_area.width, 2);
            buf.set_style(item_area, Style::default().bg(bg));

            let marker_span = Span::from(marker).fg(if selected && self.focused {
                ColorScheme::DARK_RIFT
            } else {
                ColorScheme::PREPPY_ROSE
            });
            Line::from(vec![marker_span, Span::from(title).bold().fg(title_color)])
                .render(Rect::new(list_area.x, y, list_area.width, 1), buf);
            Line::from(vec![Span::from("  "), Span::from(meta).fg(meta_color)])
                .render(Rect::new(list_area.x, y + 1, list_area.width, 1), buf);

            y += 3;
        }
    }
}
