use crossterm::event::MouseEventKind::{self};
use crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode};
use crossterm::execute;

use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use rotui::{Buffer, Cell, Color, Renderer};
use std::io::{self, stdout};

use std::time::{Duration, Instant};

const SAND_SYMBOL: char = '█';

fn free(b: &Buffer, x: u16, y: u16) -> bool {
    b.get(x, y).is_some_and(|c| c.symbol != SAND_SYMBOL)
}

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnableMouseCapture)?;
    let mut r = Renderer::new()?;

    let yellow = Color::Rgb(255, 255, 0);
    let cell = Cell {
        symbol: SAND_SYMBOL,
        fg: yellow,
        bg: Color::Reset,
    };

    let tick = Duration::from_millis(30);
    let mut last_tick = Instant::now();

    loop {
        if event::poll(Duration::from_millis(10))? {
            match event::read()? {
                Event::Mouse(m) => match m.kind {
                    MouseEventKind::Down(_) => {
                        r.buffer().set(m.column, m.row, cell);
                    }
                    MouseEventKind::Drag(_) => {
                        r.buffer().set(m.column, m.row, cell);
                    }
                    _ => {}
                },
                Event::Key(k) if k.code == KeyCode::Char('q') => break,
                _ => {}
            }
        }

        let now = Instant::now();
        if now.duration_since(last_tick) >= tick {
            last_tick = now; // or += tick for less drift

            for y in (0..r.buffer().height.saturating_sub(1)).rev() {
                for x in 0..r.buffer().width {
                    let b = r.buffer();
                    if !b.get(x, y).is_some_and(|c| c.symbol == SAND_SYMBOL) {
                        continue;
                    }

                    let target = if free(b, x, y + 1) {
                        Some(x)
                    } else if x > 0 && free(b, x - 1, y + 1) {
                        Some(x - 1)
                    } else if free(b, x + 1, y + 1) {
                        Some(x + 1)
                    } else {
                        None
                    };

                    if let Some(nx) = target {
                        b.set(nx, y + 1, cell);
                        b.set(x, y, Cell::default());
                    }
                }
            }
        }

        r.render()?;
    }
    execute!(stdout, DisableMouseCapture)?;
    disable_raw_mode()?;
    Ok(())
}
