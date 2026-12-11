use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, Paragraph};

use crate::model::save_config;
use crate::tui::app::App;
use crate::tui::palette;
use crate::tui::popup::centered;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    Master,
    MaxQueue,
    MaxQueueSeconds,
    IdleTimeout,
    LeadIn,
    Metronome,
    Mouse,
    Key(usize),
}

const ROWS: [Row; 19] = [Row::Master, Row::MaxQueue, Row::MaxQueueSeconds, Row::IdleTimeout, Row::LeadIn, Row::Metronome, Row::Mouse, Row::Key(0), Row::Key(1), Row::Key(2), Row::Key(3), Row::Key(4), Row::Key(5), Row::Key(6), Row::Key(7), Row::Key(8), Row::Key(9), Row::Key(10), Row::Key(11)];

#[derive(Debug, Default)]
pub struct SettingsState {
    pub selected: usize,
    pub capturing: Option<usize>,
}

pub fn handle_key(app: &mut App, key: KeyEvent) {
    if let Some(pad) = app.settings.capturing {
        match key.code {
            KeyCode::Esc => {
                app.settings.capturing = None;
                app.status("key capture cancelled");
            }
            KeyCode::Char(c) => {
                assign_key(app, pad, c.to_ascii_lowercase());
                app.settings.capturing = None;
            }
            _ => {}
        }
        return;
    }
    match key.code {
        KeyCode::Esc => app.settings_open = false,
        KeyCode::Up => app.settings.selected = app.settings.selected.saturating_sub(1),
        KeyCode::Down => app.settings.selected = (app.settings.selected + 1).min(ROWS.len() - 1),
        KeyCode::Char('-') | KeyCode::Char('_') => adjust(app, -1),
        KeyCode::Char('+') | KeyCode::Char('=') => adjust(app, 1),
        KeyCode::Enter => toggle_or_capture(app),
        _ => {}
    }
}

fn adjust(app: &mut App, dir: i32) {
    let settings = &mut app.config.settings;
    match ROWS[app.settings.selected] {
        Row::Master => settings.master_volume = ((settings.master_volume * 100.0) as i32 + dir * 5).clamp(0, 100) as f32 / 100.0,
        Row::MaxQueue => settings.max_queue = ((settings.max_queue as i32) + dir).clamp(1, 100) as u32,
        Row::MaxQueueSeconds => settings.max_queue_seconds = ((settings.max_queue_seconds as i32) + dir * 10).clamp(1, 3600) as u32,
        Row::IdleTimeout => settings.idle_timeout_s = ((settings.idle_timeout_s as i32) + dir).clamp(1, 300) as u64,
        Row::LeadIn => settings.lead_in_ms = ((settings.lead_in_ms as i32) + dir * 50).clamp(0, 2000) as u32,
        Row::Metronome => settings.metronome = !settings.metronome,
        Row::Mouse => settings.mouse = !settings.mouse,
        Row::Key(_) => {}
    }
    persist(app);
}

fn toggle_or_capture(app: &mut App) {
    match ROWS[app.settings.selected] {
        Row::Metronome => {
            app.config.settings.metronome = !app.config.settings.metronome;
            persist(app);
        }
        Row::Mouse => {
            app.config.settings.mouse = !app.config.settings.mouse;
            persist(app);
        }
        Row::Key(pad) => {
            app.settings.capturing = Some(pad);
            app.status(format!("press a key for pad {pad} (Esc cancels)"));
        }
        _ => {}
    }
}

fn assign_key(app: &mut App, pad: usize, key: char) {
    let label = key.to_string();
    let map = app.config.settings.keymap.entry("3x4".to_string()).or_default();
    while map.len() < 12 {
        map.push(String::new());
    }
    if map.iter().enumerate().any(|(i, k)| i != pad && k == &label) {
        app.status(format!("key '{label}' is already used"));
        return;
    }
    map[pad] = label.clone();
    persist(app);
    app.status(format!("pad {pad} is now '{label}'"));
}

fn persist(app: &mut App) {
    app.audio.set_master(app.config.settings.master_volume);
    if let Err(error) = save_config(&app.data_dir, &app.config) {
        app.status(format!("cannot save settings: {error}"));
    }
}

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let popup = centered(area, 46, 23);
    frame.render_widget(Clear, popup);
    let rows_area = ratatui::layout::Layout::vertical([ratatui::layout::Constraint::Fill(1), ratatui::layout::Constraint::Length(1)]).split(popup);
    let settings = &app.config.settings;
    let keymap = settings.keymap.get("3x4").cloned().unwrap_or_default();
    let rows: Vec<(String, String)> = ROWS
        .iter()
        .map(|row| match row {
            Row::Master => ("master volume".to_string(), format!("{}%", (settings.master_volume * 100.0) as i32)),
            Row::MaxQueue => ("max queue".to_string(), settings.max_queue.to_string()),
            Row::MaxQueueSeconds => ("max queue seconds".to_string(), settings.max_queue_seconds.to_string()),
            Row::IdleTimeout => ("idle timeout s".to_string(), settings.idle_timeout_s.to_string()),
            Row::LeadIn => ("lead-in ms".to_string(), settings.lead_in_ms.to_string()),
            Row::Metronome => ("metronome".to_string(), if settings.metronome { "on".to_string() } else { "off".to_string() }),
            Row::Mouse => ("mouse".to_string(), if settings.mouse { "on".to_string() } else { "off".to_string() }),
            Row::Key(pad) => (format!("pad {pad} key"), keymap.get(*pad).cloned().unwrap_or_default()),
        })
        .collect();
    let visible = (rows_area[0].height as usize).saturating_sub(2);
    let start = app.settings.selected.saturating_sub(visible.saturating_sub(1)).min(rows.len().saturating_sub(visible));
    let items: Vec<ListItem> = rows
        .iter()
        .enumerate()
        .skip(start)
        .take(visible)
        .map(|(i, (label, value))| {
            let style = if i == app.settings.selected { palette::selected() } else { ratatui::style::Style::default() };
            ListItem::new(Line::from(format!("{label:<18}{value}"))).style(style)
        })
        .collect();
    let title = if app.settings.capturing.is_some() { "Settings (press a key…)" } else { "Settings" };
    let widget = List::new(items).block(Block::default().title(title).borders(Borders::ALL));
    frame.render_widget(widget, rows_area[0]);
    let footer = Paragraph::new(Line::from("↑↓ select · -/+ adjust · Enter toggle · Esc")).style(palette::dim());
    frame.render_widget(footer, rows_area[1]);
}
