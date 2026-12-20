use crossterm::event::{self, Event, KeyCode};
use rotui::{Block, BorderType, Color, Rect, Renderer};
use std::{io, time::Duration};

fn main() -> io::Result<()> {
    let mut r = Renderer::new()?;
    let mut tick: u16 = 0;

    loop {
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') {
                    break;
                }
            }
        }

        tick = tick.wrapping_add(1);

        r.draw(|f| {
            let area = f.area();

            // border around the whole screen
            f.render_widget(Block::new().border_type(BorderType::Rounded), area);

            // smaller box, inset by 2
            f.render_widget(
                Block::new().border_type(BorderType::Rounded),
                Rect::new(2, 1, 20, 5),
            );

            // text that moves, to prove the clear works
            let x = 4 + (tick / 2) % 14;
            f.buffer()
                .set_str("hello", x, 3, Color::Reset, Color::Reset);

            // live size readout
            let msg = format!("{}x{} | q to quit", area.width, area.height);
            f.buffer().set_str(
                &msg,
                2,
                area.height.saturating_sub(2),
                Color::Reset,
                Color::Reset,
            );
        })?;
    }
    Ok(())
}
