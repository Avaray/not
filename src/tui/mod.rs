pub mod app;
pub mod audio;
pub mod create;
pub mod help;
pub mod library;
pub mod manager;
pub mod pads;
pub mod palette;
pub mod popup;
pub mod settings;
pub mod steps;
pub mod tracker;
pub mod undo;

pub use app::{App, View};

use crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind, MouseButton, MouseEventKind};
use std::path::Path;
use std::time::Duration;

pub fn run(data_dir: &Path) -> i32 {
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
    let mut terminal = ratatui::init();
    let mut mouse_on = false;
    loop {
        app.tick();
        if terminal.draw(|frame| app.render(frame)).is_err() {
            break;
        }
        if app.should_quit {
            break;
        }
        let want_mouse = app.mouse_wanted();
        if want_mouse != mouse_on {
            let mut target = std::io::stdout();
            if want_mouse {
                let _ = crossterm::execute!(target, EnableMouseCapture);
            } else {
                let _ = crossterm::execute!(target, DisableMouseCapture);
            }
            mouse_on = want_mouse;
        }
        match event::poll(Duration::from_millis(100)) {
            Ok(true) => match event::read() {
                Ok(Event::Key(key)) if key.kind == KeyEventKind::Press => app.handle_key(key),
                Ok(Event::Key(key)) if key.kind == KeyEventKind::Release => app.handle_release(key),
                Ok(Event::Mouse(mouse)) if mouse.kind == MouseEventKind::Down(MouseButton::Left) => app.handle_mouse(mouse.column, mouse.row),
                Ok(_) => {}
                Err(_) => break,
            },
            Ok(false) => {}
            Err(_) => break,
        }
    }
    if mouse_on {
        let _ = crossterm::execute!(std::io::stdout(), DisableMouseCapture);
    }
    ratatui::restore();
    0
}
