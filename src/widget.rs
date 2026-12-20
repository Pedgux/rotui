use crate::{Buffer, Color, layout::Rect};

pub trait Widget {
    fn render(self, area: Rect, buffer: &mut Buffer);
}

#[derive(Clone, Copy, Default)]
pub struct Style {
    pub fg: Option<Color>,
    pub bg: Option<Color>,
}

#[derive(Clone, Copy, Default)]
pub enum BorderType {
    #[default]
    Light,
    Heavy,
    Double,
    Rounded,
}

pub struct BorderSet {
    pub top_left: char,
    pub top_right: char,
    pub bottom_left: char,
    pub bottom_right: char,
    pub horizontal: char,
    pub vertical: char,
}

impl BorderType {
    pub fn set(self) -> BorderSet {
        match self {
            BorderType::Light => BorderSet {
                top_left: '┌',
                top_right: '┐',
                bottom_left: '└',
                bottom_right: '┘',
                horizontal: '─',
                vertical: '│',
            },
            BorderType::Heavy => BorderSet {
                top_left: '┏',
                top_right: '┓',
                bottom_left: '┗',
                bottom_right: '┛',
                horizontal: '━',
                vertical: '┃',
            },
            BorderType::Double => BorderSet {
                top_left: '╔',
                top_right: '╗',
                bottom_left: '╚',
                bottom_right: '╝',
                horizontal: '═',
                vertical: '║',
            },
            BorderType::Rounded => BorderSet {
                top_left: '╭',
                top_right: '╮',
                bottom_left: '╰',
                bottom_right: '╯',
                horizontal: '─',
                vertical: '│',
            },
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Block {
    border_type: BorderType,
}

impl Block {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn border_type(mut self, border_type: BorderType) -> Self {
        self.border_type = border_type;
        self
    }
}

impl Widget for Block {
    fn render(self, area: Rect, buffer: &mut Buffer) {
        let left = area.x;
        let top = area.y;
        let right = area.right();
        let bottom = area.bottom();

        // can't have blocks with less than size 2.
        if area.width < 2 || area.height < 2 {
            return;
        }

        // uhh no
        if right >= buffer.width || bottom >= buffer.height {
            return;
        }

        let s = self.border_type.set();

        // set the corners
        buffer.set_char(s.top_left, left, top, Color::Reset, Color::Reset);
        buffer.set_char(s.bottom_left, left, bottom, Color::Reset, Color::Reset);
        buffer.set_char(s.top_right, right, top, Color::Reset, Color::Reset);
        buffer.set_char(s.bottom_right, right, bottom, Color::Reset, Color::Reset);

        // fill in the verticals
        for y in top + 1..bottom {
            buffer.set_char(s.vertical, left, y, Color::Reset, Color::Reset);
            buffer.set_char(s.vertical, right, y, Color::Reset, Color::Reset);
        }

        // fill in the horizontals
        for x in left + 1..right {
            buffer.set_char(s.horizontal, x, top, Color::Reset, Color::Reset);
            buffer.set_char(s.horizontal, x, bottom, Color::Reset, Color::Reset);
        }
    }
}
