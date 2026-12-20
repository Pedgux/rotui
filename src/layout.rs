#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rect {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

impl Rect {
    pub fn new(x: u16, y: u16, width: u16, height: u16) -> Self {
        Self {
            x,
            y,
            width: width.min(u16::MAX - x), // x + width must fit in the u16
            height: height.min(u16::MAX - y), // y + height must fit in the u16
        }
    }

    // last column / row *inside* the rect (inclusive)
    pub fn right(&self) -> u16 {
        self.x.saturating_add(self.width).saturating_sub(1)
    }
    pub fn bottom(&self) -> u16 {
        self.y.saturating_add(self.height).saturating_sub(1)
    }

    // shrink by n cells on every side
    pub fn shrink(&self, n: u16) -> Rect {
        let w = self.width.saturating_sub(n * 2);
        let h = self.height.saturating_sub(n * 2);
        if w == 0 || h == 0 {
            return Rect::new(self.x, self.y, 0, 0);
        }
        Rect::new(self.x + n, self.y + n, w, h)
    }

    pub fn inner(&self) -> Rect {
        self.shrink(1)
    }
}
