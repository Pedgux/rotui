use crate::{Buffer, Color, layout::Rect};

pub trait Widget {
    fn render(&self, area: &Rect, buffer: &mut Buffer);
}

pub struct Block;

// will use the light box drawing characters for now, styles later
impl Widget for Block {
    fn render(&self, area: &Rect, buffer: &mut Buffer) {
        let left = area.x;
        let top = area.y;
        let right = area.right();
        let bottom = area.bottom();

        if right > buffer.width || bottom > buffer.height {
            return;
        }

        // set the corners
        buffer.set_char('┌', left, top, Color::Reset, Color::Reset);
        buffer.set_char('└', left, bottom, Color::Reset, Color::Reset);
        buffer.set_char('┐', right, top, Color::Reset, Color::Reset);
        buffer.set_char('┘', right, bottom, Color::Reset, Color::Reset);

        // fill in the verticals
        for y in top + 1..bottom {
            buffer.set_char('│', left, y, Color::Reset, Color::Reset);
            buffer.set_char('│', right, y, Color::Reset, Color::Reset);
        }

        // fill in the horizontals
        for x in left + 1..right {
            buffer.set_char('─', x, top, Color::Reset, Color::Reset);
            buffer.set_char('─', x, bottom, Color::Reset, Color::Reset);
        }
    }
}
