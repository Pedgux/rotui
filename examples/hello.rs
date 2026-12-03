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
                    break Ok(());
                }
            }
        }

        r.buffer().set_str(
            "normal prints, |日日| is printed at {0,1} AND |a| is being printed at {0,1}",
            0,
            0,
            green,
            Color::Reset,
        );
        r.buffer().set_str("日日", 0, 1, green, Color::Reset);
        r.buffer().set_str("a", 0, 1, green, Color::Reset);

        r.buffer().set_str("get prints", 0, 3, green, Color::Reset);
        let text = format!(
            "x=0 shows {:?} via get",
            r.buffer().get(0, 1).unwrap().symbol
        );
        r.buffer().set_str(&text, 0, 4, green, Color::Reset);
        let text = format!(
            "x=1 shows {:?} via get",
            r.buffer().get(1, 1).unwrap().symbol
        );
        r.buffer().set_str(&text, 0, 5, green, Color::Reset);
        let text = format!(
            "x=2 shows {:?} via get",
            r.buffer().get(2, 1).unwrap().symbol
        );
        r.buffer().set_str(&text, 0, 6, green, Color::Reset);

        r.render()?;
    }
}
