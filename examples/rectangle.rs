use crossterm::event::{self, Event, KeyCode};
use rotui::{Cell, Color, Renderer};
use std::io::{self};

fn main() -> io::Result<()> {
    let mut r = Renderer::new()?;

    let blue = Color::Rgb(0, 0, 255);
    let cell = Cell {
        symbol: ' ',
        fg: Color::Reset,
        bg: blue,
    };

    loop {
        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key_event) = event::read()? {
                if key_event.code == KeyCode::Char('q') {
                    break;
                }
            }
        }

        r.buffer().set_rect(&cell, 0, 0, 25, 5, true);
        r.buffer()
            .set_str("I'm a blue rectangle!", 2, 2, Color::Reset, blue);

        r.render()?;
    }
    Ok(())
}
