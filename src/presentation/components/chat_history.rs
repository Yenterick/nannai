use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Padding, Paragraph, StatefulWidget, Widget},
};

use crate::{
    domain::models::message::MessageRole,
    presentation::{
        state::{app_state::ChatEntry, chat_history_state::ChatHistoryState},
        theme::color_scheme::ColorScheme,
    },
};

struct Bubble {
    lines: Vec<String>,
    title: &'static str,
    color: Color,
    right: bool,
    width: u16,
    height: u16,
}

impl Bubble {
    fn new(entry: &ChatEntry, max_text_width: usize) -> Bubble {
        let (title, color, right, text) = match entry {
            ChatEntry::Error(error) => {
                (" error ", ColorScheme::TRUE_CRIMSON, false, error.as_str())
            }
            ChatEntry::Message(message) => {
                let (title, color, right) = match message.role {
                    MessageRole::User => (" you ", ColorScheme::PREPPY_ROSE, true),
                    MessageRole::System => (" system ", ColorScheme::DISTINCT_PURPLE, false),
                    MessageRole::Tool => (" tool ", ColorScheme::DISTINCT_PURPLE, false),
                    MessageRole::Assistant => (" nannai ", ColorScheme::DISTINCT_PURPLE, false),
                };
                (
                    title,
                    color,
                    right,
                    message.content.as_deref().unwrap_or(""),
                )
            }
        };

        Bubble::build(wrap(text, max_text_width), title, color, right)
    }

    fn pending(max_text_width: usize) -> Bubble {
        let lines = wrap("...", max_text_width);
        Bubble::build(lines, " nannai ", ColorScheme::DISTINCT_PURPLE, false)
    }

    fn build(lines: Vec<String>, title: &'static str, color: Color, right: bool) -> Bubble {
        let text_width = lines
            .iter()
            .map(|line| line.chars().count())
            .max()
            .unwrap_or(0)
            .max(title.chars().count());

        Bubble {
            width: text_width as u16 + 4,
            height: lines.len() as u16 + 2,
            lines,
            title,
            color,
            right,
        }
    }
}

impl Widget for &Bubble {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let alignment = if self.right {
            Alignment::Right
        } else {
            Alignment::Left
        };

        Paragraph::new(
            self.lines
                .iter()
                .map(|line| Line::from(line.as_str()))
                .collect::<Vec<Line>>(),
        )
        .alignment(alignment)
        .fg(self.color)
        .block(
            Block::bordered()
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(self.color))
                .title(Line::from(self.title).bold().alignment(alignment))
                .padding(Padding::horizontal(1)),
        )
        .bg(ColorScheme::POWER_OUTAGE)
        .render(area, buf);
    }
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();

    for paragraph in text.lines() {
        let mut current = String::new();

        for word in paragraph.split_whitespace() {
            let mut word = word.to_string();

            while word.chars().count() > width {
                if !current.is_empty() {
                    lines.push(std::mem::take(&mut current));
                }

                lines.push(word.chars().take(width).collect());
                word = word.chars().skip(width).collect();
            }

            if word.is_empty() {
                continue;
            }

            if !current.is_empty() && current.chars().count() + 1 + word.chars().count() > width {
                lines.push(std::mem::take(&mut current));
            }

            if !current.is_empty() {
                current.push(' ');
            }

            current.push_str(&word);
        }

        lines.push(current);
    }

    if lines.is_empty() {
        lines.push(String::new());
    }

    lines
}

pub struct ChatHistory<'a> {
    entries: &'a [ChatEntry],
    waiting: bool,
    has_older: bool,
    loading_older: bool,
    placeholder: &'a str,
}

impl<'a> ChatHistory<'a> {
    pub fn new(entries: &'a [ChatEntry], waiting: bool) -> ChatHistory<'a> {
        ChatHistory {
            entries,
            waiting,
            has_older: false,
            loading_older: false,
            placeholder: "",
        }
    }

    /// Show a banner above the first message telling that older pages exist.
    pub fn older(mut self, has_older: bool, loading_older: bool) -> Self {
        self.has_older = has_older;
        self.loading_older = loading_older;
        self
    }

    /// Text shown centered when there is nothing to display.
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }
}

impl StatefulWidget for ChatHistory<'_> {
    type State = ChatHistoryState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        state.viewport_height = area.height;

        if area.width < 8 || area.height == 0 {
            return;
        }

        if self.entries.is_empty() && !self.waiting && !self.loading_older {
            state.scroll = 0;
            state.at_top = true;

            let y = area.y + area.height / 2;
            Paragraph::new(Line::from(self.placeholder).italic())
                .alignment(Alignment::Center)
                .fg(ColorScheme::NEON_VIOLET)
                .render(Rect::new(area.x, y, area.width, 1), buf);
            return;
        }

        let max_text_width = (area.width as usize * 7 / 10).saturating_sub(4).max(1);

        let mut bubbles: Vec<Bubble> = self
            .entries
            .iter()
            .map(|entry| Bubble::new(entry, max_text_width))
            .collect();

        if self.waiting {
            bubbles.push(Bubble::pending(max_text_width));
        }

        let banner = if self.loading_older {
            Some("loading older messages...")
        } else if self.has_older {
            Some("↑ scroll up for older messages")
        } else {
            None
        };
        let banner_height: u16 = if banner.is_some() { 2 } else { 0 };

        let total_height: u16 =
            banner_height + bubbles.iter().map(|bubble| bubble.height + 1).sum::<u16>();
        let max_scroll = total_height.saturating_sub(area.height);
        state.scroll = state.scroll.min(max_scroll);
        state.at_top = state.scroll == max_scroll;

        let canvas_area = Rect::new(0, 0, area.width, total_height.max(area.height));
        let mut canvas = Buffer::empty(canvas_area);
        canvas.set_style(canvas_area, Style::default().bg(ColorScheme::DARK_RIFT));

        if let Some(banner) = banner {
            Paragraph::new(Line::from(banner).italic())
                .alignment(Alignment::Center)
                .fg(ColorScheme::NEON_VIOLET)
                .render(Rect::new(0, 0, area.width, 1), &mut canvas);
        }

        let mut y = banner_height;

        for bubble in &bubbles {
            let width = bubble.width.min(area.width);
            let x = if bubble.right { area.width - width } else { 0 };

            bubble.render(Rect::new(x, y, width, bubble.height), &mut canvas);

            y += bubble.height + 1;
        }

        let offset = max_scroll - state.scroll;

        for row in 0..area.height {
            for column in 0..area.width {
                buf[(area.x + column, area.y + row)] = canvas[(column, offset + row)].clone();
            }
        }
    }
}
