use crate::{Buffer, Rect, Widget};

pub struct Frame<'a> {
    buffer: &'a mut Buffer,
}

impl<'a> Frame<'a> {
    pub(crate) fn new(buffer: &'a mut Buffer) -> Self {
        Self { buffer }
    }

    pub fn area(&self) -> Rect {
        Rect::new(0, 0, self.buffer.width, self.buffer.height)
    }

    pub fn render_widget<W: Widget>(&mut self, widget: W, area: Rect) {
        widget.render(area, self.buffer);
    }

    // escape hatch for raw set_str / set_char etc.
    pub fn buffer(&mut self) -> &mut Buffer {
        self.buffer
    }
}
