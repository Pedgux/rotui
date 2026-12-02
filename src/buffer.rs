use crate::{Cell, Color};

pub struct Buffer {
    pub width: u16,
    pub height: u16,
    pub(crate) content: Vec<Cell>,
    pub(crate) dirty_rows: Vec<bool>, // hodls dirty row indexes.
}

impl Buffer {
    pub fn new(width: u16, height: u16) -> Self {
        let size = (width as usize) * (height as usize);
        Self {
            width,
            height,
            content: vec![Cell::default(); size],
            dirty_rows: vec![false; height as usize],
        }
    }

    #[inline]
    fn in_bounds(&self, x: u16, y: u16) -> bool {
        x < self.width && y < self.height
    }

    #[inline]
    fn index_of(&self, x: u16, y: u16) -> usize {
        (y as usize) * (self.width as usize) + (x as usize)
    }

    #[inline]
    pub fn set(&mut self, x: u16, y: u16, mut cell: Cell) {
        if self.in_bounds(x, y) {
            // ' '(space) doesn't have a foreground, so
            // we can standardize to ease comparisons
            if cell.symbol == ' ' {
                cell.fg = Color::Reset;
            }
            // mark the row as dirty
            self.dirty_rows[y as usize] = true;
            // set the cell
            let idx = self.index_of(x, y);
            self.content[idx] = cell;
        }
    }

    #[inline]
    pub fn set_str(&mut self, string: &str, x: u16, y: u16, fg: Color, bg: Color) {
        let mut cursor_x = x;
        for symbol in string.chars() {
            if !self.in_bounds(cursor_x, y) {
                break;
            }
            self.set(cursor_x, y, Cell { symbol, fg, bg });
            cursor_x += 1;
        }
    }

    #[inline]
    pub fn get(&self, x: u16, y: u16) -> Option<&Cell> {
        if self.in_bounds(x, y) {
            let idx = self.index_of(x, y);
            Some(&self.content[idx])
        } else {
            None
        }
    }

    #[inline]
    pub fn get_mut(&mut self, x: u16, y: u16) -> Option<&mut Cell> {
        if self.in_bounds(x, y) {
            // mark the row as dirty
            self.dirty_rows[y as usize] = true;
            // return the cell
            let idx = self.index_of(x, y);
            Some(&mut self.content[idx])
        } else {
            None
        }
    }
}
