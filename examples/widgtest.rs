use crossterm::event::{self, Event, KeyCode};
use rotui::{Block, Rect, Renderer};
use std::io::{self};

fn main() -> io::Result<()> {
    let mut r = Renderer::new()?;

    loop {
        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key_event) = event::read()? {
                if key_event.code == KeyCode::Char('q') {
                    break;
                }
            }
        }

        r.render_widget(&Block, Rect::new(2, 1, 20, 5));

        r.render()?;
    }
    Ok(())
}
