use ratatui::{Terminal, widgets::Paragraph};
use std::{
    io::Write,
    time::{Duration, Instant},
};
use terminal_games_sdk::{
    app,
    terminal::{TerminalGamesBackend, TerminalReader},
    terminput,
};

use crate::game::Game;

mod game;
mod generate;

#[used]
static TERMINAL_GAMES_MANIFEST: &[u8] = include_bytes!("../terminal-games.json");

const FRAME_DURATION: Duration = Duration::from_nanos(1_000_000_000 / 60);

fn main() -> std::io::Result<()> {
    let mut terminal = Terminal::new(TerminalGamesBackend::new(std::io::stdout()))?;
    terminal.clear()?;
    std::io::stdout().write(b"\x1b[?1003h")?;

    let mut terminal_reader = TerminalReader {};
    let mut next_frame = Instant::now();

    let mut game = Game::new();

    let mut current_time = Instant::now();

    'outer: loop {
        if app::graceful_shutdown_poll() {
            break;
        }

        for event in &mut terminal_reader {
            if let Some(key_event) = event.as_key() {
                match key_event {
                    terminput::key!(terminput::KeyCode::Char('q')) => break 'outer,
                    _ => {}
                }
            }
            let next_time = Instant::now();
            game.update(event, next_time - current_time);
            current_time = next_time;
        }

        terminal.draw(|frame| {
            game.render(frame);
        })?;

        next_frame += FRAME_DURATION;
        if let Some(remaining) = next_frame.checked_duration_since(Instant::now()) {
            std::thread::sleep(remaining);
        }
    }

    std::io::stdout().write(b"\x1b[?1003l")?;
    Ok(())
}
