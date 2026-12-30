use std::sync::OnceLock;

use image::{
    RgbaImage,
    imageops::{self, FilterType},
};
use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Constraint, Flex, Layout, Rect, Size},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Widget},
};

use ratatui_image::{Image, Resize, picker::Picker, protocol::Protocol};

use crate::{
    config::Config,
    presentation::{components::chat_message::ChatMessage, theme::color_scheme::ColorScheme},
};

pub fn render(frame: &mut Frame, area: Rect, items: &[ChatMessage], cfg: &Config) {
    let [header, inner] = Layout::vertical([Constraint::Length(7), Constraint::Fill(1)])
        .horizontal_margin(1)
        .areas(area);

    let header_block = Block::new()
        .borders(Borders::BOTTOM)
        .style(Style::default().fg(ColorScheme::NEON_VIOLET));
    let header_inner = header_block.inner(header);
    header_block.render(header, frame.buffer_mut());

    let [image_block, information] =
        Layout::horizontal([Constraint::Length(16), Constraint::Fill(1)])
            .horizontal_margin(1)
            .areas(header_inner);

    static LOGO: OnceLock<Protocol> = OnceLock::new();

    let img = LOGO.get_or_init(|| {
        let picker = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());

        let dyn_img = image::load_from_memory(include_bytes!("../../../assets/nannai.png"))
            .expect("embedded logo is a valid PNG");
        let font_size = picker.font_size();

        let scale = (u32::from(image_block.width * font_size.width) / dyn_img.width())
            .min(u32::from(image_block.height * font_size.height) / dyn_img.height())
            .max(1);
        let dyn_img = dyn_img.resize_exact(
            dyn_img.width() * scale,
            dyn_img.height() * scale,
            FilterType::Nearest,
        );
        let height = u32::from(image_block.height * font_size.height);
        let mut canvas = RgbaImage::new(dyn_img.width(), height);
        imageops::overlay(
            &mut canvas,
            &dyn_img,
            0,
            (i64::from(height) - i64::from(dyn_img.height())) / 2,
        );
        let size = Size::new(
            canvas.width().div_ceil(font_size.width as u32) as u16,
            image_block.height,
        );

        picker
            .new_protocol(canvas.into(), size, Resize::Fit(None))
            .expect("logo can be encoded for the terminal")
    });
    Image::new(img).render(image_block, frame.buffer_mut());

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
