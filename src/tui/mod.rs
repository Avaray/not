pub mod app;
pub mod audio;
pub mod create;
pub mod help;
pub mod library;
pub mod manager;
pub mod palette;
pub mod popup;
pub mod settings;
pub mod steps;
pub mod studio;
pub mod tracker;
pub mod undo;
pub mod voice;

pub use app::{App, View};

use crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind};
use ratatui::layout::Rect;
use std::path::Path;
use std::time::Duration;

/// Content rect inside a bordered block, padded one cell from the frame.
/// Stateful widgets (List/Table) render without their own block into this.
pub fn inner_pad(area: Rect) -> Rect {
    Rect { x: area.x + 2, y: area.y + 1, width: area.width.saturating_sub(4), height: area.height.saturating_sub(2) }
}

pub fn run(data_dir: &Path, experimental_ui: bool) -> i32 {
    use crate::model::DataError;
    let mut app = match App::new(data_dir) {
        Ok(app) => app,
        Err(error) => {
            let code = match &error {
                app::AppStartError::Data(DataError::CorruptConfig { .. } | DataError::UnsupportedConfigVersion { .. }) => 3,
                app::AppStartError::Data(_) => 1,
                app::AppStartError::Audio(_) => 2,
            };
            match error {
                app::AppStartError::Data(error) => eprintln!("{error}"),
                app::AppStartError::Audio(_) => eprintln!("audio device unavailable"),
            }
            return code;
        }
    };
    app.experimental_ui = experimental_ui;
    if experimental_ui {
        let _ = crossterm::execute!(std::io::stdout(), EnableMouseCapture);
    }
    let mut terminal = ratatui::init();
    loop {
        app.tick();
        if terminal.draw(|frame| app.render(frame)).is_err() {
            break;
        }
        if app.should_quit {
            break;
        }
        match event::poll(Duration::from_millis(100)) {
            Ok(true) => match event::read() {
                Ok(Event::Key(key)) if key.kind == KeyEventKind::Press => app.handle_key(key),
                Ok(Event::Key(key)) if key.kind == KeyEventKind::Release => app.handle_release(key),
                Ok(Event::Mouse(mouse)) => app.handle_mouse(mouse),
                Ok(_) => {}
                Err(_) => break,
            },
            Ok(false) => {}
            Err(_) => break,
        }
    }
    if experimental_ui {
        let _ = crossterm::execute!(std::io::stdout(), DisableMouseCapture);
    }
    ratatui::restore();
    0
}
