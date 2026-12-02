#[allow(unused_imports)]
use crossterm::{
    ExecutableCommand, cursor,
    event::{self, Event, KeyCode},
    terminal,
};
#[allow(unused_imports)]
use rotui::{Buffer, Cell, Color, TermGuard, TerminalScreen};
#[allow(unused_imports)]
use std::io::{self, BufWriter, Write};

fn main() -> io::Result<()> {
    // --- INIT ---
    use crossterm::{ExecutableCommand, terminal};
    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    stdout.execute(terminal::EnterAlternateScreen)?;
    stdout.execute(cursor::Hide)?;
    // guard the terminal from scary leftovers
    let _guard = TermGuard;

    let (width, height) = terminal::size()?;
    let mut screen = TerminalScreen::new(width, height);
    // --- END INIT ---

    // render thread!
    let handle = std::thread::spawn(move || -> io::Result<()> {
        let mut writer = BufWriter::with_capacity(65536, stdout.lock()); // uhh why 64 kilobytes?? oh l1 cache
        screen.back.set(
            19,
            7,
            Cell {
                symbol: '*',
                fg: Color::Rgb(255, 140, 0),
                bg: Color::Reset,
            },
        );
        loop {
            if event::poll(std::time::Duration::from_millis(100))? {
                if let Event::Key(key_event) = event::read()? {
                    if key_event.code == KeyCode::Char('q') {
                        break;
                    }
                }
            }
            screen.back.set_str(
                "Hello, Green World!",
                10,
                5,
                Color::Rgb(0, 255, 0),
                Color::Reset,
            );
            screen.render(&mut writer)?;
            writer.flush()?;
        }
        Ok(())
    });

    // You shall not pass! (unless you press q, or idk crash)
    handle
        .join()
        .map_err(|_| io::Error::new(io::ErrorKind::Other, "render thread panicked uh oh"))??;
    Ok(())
}
