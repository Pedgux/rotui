use crossterm::{ExecutableCommand, cursor, terminal};
use std::io::{self, BufWriter, Write};

use crate::buffer::Buffer;
use crate::screen::TerminalScreen;

pub struct Renderer {
    screen: TerminalScreen,
    writer: BufWriter<io::Stdout>,
    _guard: TermGuard, //fields drop in order, so the writer flushes before the terminal is restored
}

impl Renderer {
    pub fn new() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let guard = TermGuard;

        let mut stdout = io::stdout();
        stdout.execute(terminal::EnterAlternateScreen)?;
        stdout.execute(cursor::Hide)?;

        let (w, h) = terminal::size()?;

        Ok(Self {
            screen: TerminalScreen::new(w, h),
            writer: BufWriter::with_capacity(65536, stdout),
            _guard: guard,
        })
    }

    pub fn size(&self) -> (u16, u16) {
        (self.screen.back.width, self.screen.back.height)
    }
    pub fn buffer(&mut self) -> &mut Buffer {
        &mut self.screen.back
    }
    pub fn render(&mut self) -> io::Result<()> {
        self.screen.render(&mut self.writer)?;
        self.writer.flush()?;
        Ok(())
    }
}

// Cleans up on drop.
struct TermGuard;

impl Drop for TermGuard {
    fn drop(&mut self) {
        let _ = crossterm::execute!(
            io::stdout(),
            crossterm::style::ResetColor,
            crossterm::cursor::Show,
            terminal::LeaveAlternateScreen,
            cursor::Show,
        );
        let _ = terminal::disable_raw_mode();
    }
}
