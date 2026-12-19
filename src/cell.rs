use crossterm::style::Color as Clr;
// marker for the cells after unicode characters wider than 1
pub(crate) const CONTINUATION: char = '\0';

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cell {
    pub symbol: char,
    pub fg: Color, // Foreground color
    pub bg: Color, // Background color
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            symbol: ' ',
            fg: Color::default(),
            bg: Color::default(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Color {
    Reset,
    Rgb(u8, u8, u8), // Truecolor (24-bit)
}

impl Default for Color {
    fn default() -> Self {
        Color::Reset
    }
}

impl Color {
    pub(crate) fn to_ct(self) -> Clr {
        match self {
            Color::Reset => Clr::Reset,
            Color::Rgb(r, g, b) => Clr::Rgb { r, g, b },
        }
    }
}
