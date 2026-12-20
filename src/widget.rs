use crate::{Buffer, Color, layout::Rect};

pub trait Widget {
    fn render(self, area: Rect, buffer: &mut Buffer);
}

#[derive(Clone, Copy, Default)]
pub struct Style {
    pub fg: Option<Color>,
    pub bg: Option<Color>,
}

impl Style {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }
}

#[derive(Clone, Copy, Default)]
pub enum Border {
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

impl Border {
    pub(crate) fn set(self) -> BorderSet {
        match self {
            Border::Light => BorderSet {
                top_left: '┌',
                top_right: '┐',
                bottom_left: '└',
                bottom_right: '┘',
                horizontal: '─',
                vertical: '│',
            },
            Border::Heavy => BorderSet {
                top_left: '┏',
                top_right: '┓',
                bottom_left: '┗',
                bottom_right: '┛',
                horizontal: '━',
                vertical: '┃',
            },
            Border::Double => BorderSet {
                top_left: '╔',
                top_right: '╗',
                bottom_left: '╚',
                bottom_right: '╝',
                horizontal: '═',
                vertical: '║',
            },
            Border::Rounded => BorderSet {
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
    border: Border,
    style: Style,
}

impl Block {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn border(mut self, border: Border) -> Self {
        self.border = border;
        self
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }
}

impl Widget for Block {
    fn render(self, area: Rect, buffer: &mut Buffer) {
        let fg = self.style.fg.unwrap_or(Color::Reset);
        let bg = self.style.bg.unwrap_or(Color::Reset);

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

        let s = self.border.set();

        // set the corners
        buffer.set_char(s.top_left, left, top, fg, bg);
        buffer.set_char(s.bottom_left, left, bottom, fg, bg);
        buffer.set_char(s.top_right, right, top, fg, bg);
        buffer.set_char(s.bottom_right, right, bottom, fg, bg);

        // fill in the verticals
        for y in top + 1..bottom {
            buffer.set_char(s.vertical, left, y, fg, bg);
            buffer.set_char(s.vertical, right, y, fg, bg);
        }

        // fill in the horizontals
        for x in left + 1..right {
            buffer.set_char(s.horizontal, x, top, fg, bg);
            buffer.set_char(s.horizontal, x, bottom, fg, bg);
        }
    }
}
