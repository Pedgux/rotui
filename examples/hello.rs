use crossterm::event::{self, Event, KeyCode};
use rotui::{Color, Renderer};
use std::io::{self};

fn main() -> io::Result<()> {
    let mut r = Renderer::new()?;
    let green = Color::Rgb(0, 255, 0);

    loop {
        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key_event) = event::read()? {
                if key_event.code == KeyCode::Char('q') {
                    break;
                }
            }
        }

        r.buffer()
            .set_str("Hello Green World!", 0, 0, green, Color::Reset);

        r.render()?;
    }
    Ok(())
}
