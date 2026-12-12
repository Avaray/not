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
}

const ROWS: [Row; 5] = [Row::Master, Row::MaxQueue, Row::MaxQueueSeconds, Row::IdleTimeout, Row::LeadIn];

#[derive(Debug, Default)]
pub struct SettingsState {
    pub selected: usize,
}

pub fn handle_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => app.settings_open = false,
        KeyCode::Up => app.settings.selected = app.settings.selected.saturating_sub(1),
        KeyCode::Down => app.settings.selected = (app.settings.selected + 1).min(ROWS.len() - 1),
        KeyCode::Char('-') | KeyCode::Char('_') => adjust(app, -1),
        KeyCode::Char('+') | KeyCode::Char('=') => adjust(app, 1),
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
    }
    persist(app);
}

fn persist(app: &mut App) {
    app.audio.set_master(app.config.settings.master_volume);
    if let Err(error) = save_config(&app.data_dir, &app.config) {
        app.status(format!("cannot save settings: {error}"));
    }
}

pub fn handle_mouse(app: &mut App, area: Rect, col: u16, row: u16) {
    let popup = centered(area, 46, 9);
    let rows_area = ratatui::layout::Layout::vertical([ratatui::layout::Constraint::Fill(1), ratatui::layout::Constraint::Length(1)]).split(popup)[0];
    let inner = crate::tui::inner_pad(rows_area);
    if row < inner.y || row >= inner.y + inner.height || col < inner.x || col >= inner.x + inner.width {
        return;
    }
    let visible = (rows_area.height.saturating_sub(2) as usize).max(1);
    let start = app.settings.selected.saturating_sub(visible.saturating_sub(1)).min(ROWS.len().saturating_sub(visible));
    let i = start + (row - inner.y) as usize;
    if i < ROWS.len() {
        app.settings.selected = i;
    }
}

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let popup = centered(area, 46, 9);
    frame.render_widget(Clear, popup);
    let rows_area = ratatui::layout::Layout::vertical([ratatui::layout::Constraint::Fill(1), ratatui::layout::Constraint::Length(1)]).split(popup);
    let settings = &app.config.settings;
    let rows: Vec<(String, String)> = ROWS
        .iter()
        .map(|row| match row {
            Row::Master => ("master volume".to_string(), format!("{}%", (settings.master_volume * 100.0) as i32)),
            Row::MaxQueue => ("max queue".to_string(), settings.max_queue.to_string()),
            Row::MaxQueueSeconds => ("max queue seconds".to_string(), settings.max_queue_seconds.to_string()),
            Row::IdleTimeout => ("idle timeout s".to_string(), settings.idle_timeout_s.to_string()),
            Row::LeadIn => ("lead-in ms".to_string(), settings.lead_in_ms.to_string()),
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
    frame.render_widget(Block::default().title("Settings").borders(Borders::ALL), rows_area[0]);
    frame.render_widget(List::new(items), crate::tui::inner_pad(rows_area[0]));
    let footer = Paragraph::new(Line::from("↑↓ select · -/+ adjust · Esc")).style(palette::dim());
    frame.render_widget(footer, rows_area[1]);
}
