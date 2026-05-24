mod app;
mod domain;
mod omdb;
mod storage;
mod ui;

use anyhow::{Context, Result};
use app::App;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::{io, time::Duration};

struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> Result<Self> {
        enable_raw_mode().context("failed to enable terminal raw mode")?;
        execute!(io::stdout(), EnterAlternateScreen, EnableMouseCapture)
            .context("failed to enter alternate terminal screen")?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen, DisableMouseCapture);
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let api_key = std::env::var("OMDB_API_KEY").context(
        "OMDB_API_KEY is not set. Create an OMDb API key, then run `OMDB_API_KEY=... cargo run`.",
    )?;

    let storage = storage::LibraryStore::new()?;
    let library = storage.load()?;
    let omdb = omdb::OmdbClient::new(api_key)?;
    let mut app = App::new(library, storage, omdb);

    let _terminal_guard = TerminalGuard::enter()?;
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend).context("failed to initialize terminal")?;

    loop {
        terminal
            .draw(|frame| ui::render(frame, &app))
            .context("failed to render terminal UI")?;

        if app.should_quit {
            break;
        }

        if event::poll(Duration::from_millis(100)).context("failed to poll terminal events")? {
            let Event::Key(key) = event::read().context("failed to read terminal event")? else {
                continue;
            };

            if key.kind == KeyEventKind::Press {
                app.handle_key(key).await?;
            }
        }
    }

    Ok(())
}
