use ratatui::{
    Frame,
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, Widget},
};

use crate::presentation::components::chat_message::ChatMessage;

pub fn render(frame: &mut Frame, area: Rect, items: &[ChatMessage]) {
    let block = Block::bordered().title(" chat ");
    let inner = block.inner(area);
    block.render(area, frame.buffer_mut());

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
