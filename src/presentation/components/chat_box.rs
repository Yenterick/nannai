use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Constraint, Flex, Layout, Rect},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Widget},
};

use crate::{
    config::Config,
    presentation::{components::chat_message::ChatMessage, theme::color_scheme::ColorScheme},
};

pub fn render(frame: &mut Frame, area: Rect, items: &[ChatMessage], cfg: &Config) {
    let [header, inner] = Layout::vertical([Constraint::Length(6), Constraint::Fill(1)])
        .horizontal_margin(1)
        .areas(area);

    let header_block = Block::new()
        .borders(Borders::BOTTOM)
        .style(Style::default().fg(ColorScheme::NEON_VIOLET));
    let header_inner = header_block.inner(header);
    header_block.render(header, frame.buffer_mut());

    let [_image, information] = Layout::horizontal([Constraint::Length(16), Constraint::Fill(1)])
        .horizontal_margin(1)
        .areas(header_inner);

    let [information] = Layout::vertical([Constraint::Length(3)])
        .flex(Flex::Center)
        .areas(information);

    let lines = vec![
        Line::from(vec![
            Span::from("Nannai ").style(Style::default().bold().fg(ColorScheme::POWER_OUTAGE)),
            Span::from("1.0.0").style(Style::default().fg(ColorScheme::NEON_VIOLET)),
        ]),
        Line::from(
            Span::from(cfg.model.clone()).style(Style::default().fg(ColorScheme::NEON_VIOLET)),
        ),
        Line::from(
            Span::from(cfg.route.clone()).style(Style::default().fg(ColorScheme::NEON_VIOLET)),
        ),
    ];

    Paragraph::new(lines).render(information, frame.buffer_mut());

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let mut bottom = inner.bottom();
    for item in items.iter().rev() {
        if bottom <= inner.y {
            break;
        }
        let height = item.height(inner.width);
        if height == 0 {
            continue;
        }
        let available = bottom - inner.y;

        if height <= available {
            let rect = Rect::new(inner.x, bottom - height, inner.width, height);
            item.render(rect, frame.buffer_mut());
            bottom -= height;
        } else {
            let full = Rect::new(0, 0, inner.width, height);
            let mut scratch = Buffer::empty(full);
            item.render(full, &mut scratch);

            let skipped = height - available;
            let buf = frame.buffer_mut();
            for row in 0..available {
                for col in 0..inner.width {
                    if let Some(dst) = buf.cell_mut((inner.x + col, inner.y + row)) {
                        *dst = scratch[(col, skipped + row)].clone();
                    }
                }
            }
            break;
        }
    }
}
