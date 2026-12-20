use crossterm::{ExecutableCommand, cursor, queue, terminal};
use std::io::{self, BufWriter, Write};

use crate::screen::TerminalScreen;
use crate::{Frame, Rect};
use crate::{Widget, buffer::Buffer};

use std::sync::atomic::{AtomicBool, Ordering};

static RESTORED: AtomicBool = AtomicBool::new(false);

fn restore_terminal() {
    if RESTORED.swap(true, Ordering::SeqCst) {
        return; // already restored (by the panic hook, or a previous drop)
    }
    let _ = crossterm::execute!(
        io::stdout(),
        crossterm::style::ResetColor,
        cursor::Show,
        terminal::LeaveAlternateScreen,
    );
    let _ = terminal::disable_raw_mode();
}

fn install_panic_hook() {
    use std::sync::Once;
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let original = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            restore_terminal();
            original(info);
        }));
    });
}

pub struct Renderer {
    screen: TerminalScreen,
    writer: BufWriter<io::Stdout>,
    _guard: TermGuard,
}

impl Renderer {
    pub fn new() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        RESTORED.store(false, Ordering::SeqCst);
        let guard = TermGuard;

        let mut stdout = io::stdout();
        stdout.execute(terminal::EnterAlternateScreen)?;
        stdout.execute(cursor::Hide)?;

        install_panic_hook();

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

    fn render(&mut self) -> io::Result<()> {
        self.screen.render(&mut self.writer)?;
        self.writer.flush()?;
        Ok(())
    }

    fn autoresize(&mut self) -> io::Result<()> {
        let (w, h) = terminal::size()?;
        if (w, h) == self.size() {
            return Ok(());
        }
        self.screen.resize(w, h);
        // front is blank now, so the real terminal has to be blank too,
        // otherwise the diff skips cells and old garbage stays on screen
        queue!(self.writer, terminal::Clear(terminal::ClearType::All))?;
        Ok(())
    }

    pub fn draw<F>(&mut self, f: F) -> io::Result<()>
    where
        F: FnOnce(&mut Frame),
    {
        self.autoresize()?;
        self.screen.back.clear();
        f(&mut Frame::new(&mut self.screen.back));
        self.render()
    }

    pub fn render_widget<W: Widget>(&mut self, widget: W, area: Rect) {
        widget.render(area, &mut self.screen.back);
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        if std::thread::panicking() {
            // The panic hook already restored the main screen and printed
            // the error message. Whatever is sitting in this BufWriter is
            // stale frame data (cursor moves, glyphs) aimed at the alt
            // screen — flushing it now would paint over the panic text.
            let stale = std::mem::replace(&mut self.writer, BufWriter::new(io::stdout()));
            // a slight memory leak, which is fine as we are already panicking,
            // the kernel will clean this.
            std::mem::forget(stale);
        }
        // Normal exit: do nothing.
    }
}

// Cleans up on drop.
struct TermGuard;

impl Drop for TermGuard {
    fn drop(&mut self) {
        restore_terminal();
    }
}
