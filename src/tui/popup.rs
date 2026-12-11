use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, Paragraph};

use crate::tui::palette;

#[derive(Debug, Clone)]
pub struct TextInput {
    pub title: String,
    pub value: String,
    pub cursor: usize,
}

impl TextInput {
    pub fn new(title: &str, initial: &str) -> Self {
        Self { title: title.to_string(), cursor: initial.len(), value: initial.to_string() }
    }
}

#[derive(Debug, Clone)]
pub struct ListSelect {
    pub title: String,
    pub items: Vec<String>,
    pub selected: usize,
}

impl ListSelect {
    pub fn new(title: &str, items: Vec<String>) -> Self {
        Self { title: title.to_string(), items, selected: 0 }
    }
}

#[derive(Debug, Clone)]
pub struct Confirm {
    pub message: String,
}

#[derive(Debug, Clone)]
pub enum Popup {
    Text(TextInput),
    List(ListSelect),
    Confirm(Confirm),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PopupValue {
    Text(String),
    Index(usize),
    Yes,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PopupOutcome {
    Pending,
    Done(PopupValue),
    Cancelled,
}

impl Popup {
    pub fn handle_key(&mut self, key: KeyEvent) -> PopupOutcome {
        match self {
            Popup::Text(input) => text_key(input, key),
            Popup::List(list) => list_key(list, key),
            Popup::Confirm(_) => confirm_key(key),
        }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let popup_area = centered(area, 52, self.height());
        frame.render_widget(Clear, popup_area);
        match self {
            Popup::Text(input) => {
                let text = format!("{}▌", input.value);
                let widget = Paragraph::new(text).block(Block::default().title(input.title.as_str()).borders(Borders::ALL).border_style(palette::accent()));
                frame.render_widget(widget, popup_area);
            }
            Popup::List(list) => {
                let items: Vec<ListItem> = list
                    .items
                    .iter()
                    .enumerate()
                    .map(|(i, item)| {
                        let style = if i == list.selected { palette::selected() } else { Style::default() };
                        ListItem::new(item.as_str()).style(style)
                    })
                    .collect();
                let widget = List::new(items).block(Block::default().title(list.title.as_str()).borders(Borders::ALL).border_style(palette::accent()));
                frame.render_widget(widget, popup_area);
            }
            Popup::Confirm(confirm) => {
                let text = format!("{}\n\n[y]es / [n]o", confirm.message);
                let widget = Paragraph::new(text).block(Block::default().title("Confirm").borders(Borders::ALL).border_style(palette::warn()));
                frame.render_widget(widget, popup_area);
            }
        }
    }

    fn height(&self) -> u16 {
        match self {
            Popup::Text(_) => 3,
            Popup::List(list) => (list.items.len() as u16 + 2).clamp(5, 20),
            Popup::Confirm(_) => 6,
        }
    }
}

fn text_key(input: &mut TextInput, key: KeyEvent) -> PopupOutcome {
    match key.code {
        KeyCode::Enter => PopupOutcome::Done(PopupValue::Text(input.value.clone())),
        KeyCode::Esc => PopupOutcome::Cancelled,
        KeyCode::Backspace => {
            if input.cursor > 0 && input.cursor <= input.value.len() {
                input.value.remove(input.cursor - 1);
                input.cursor -= 1;
            }
            PopupOutcome::Pending
        }
        KeyCode::Left => {
            input.cursor = input.cursor.saturating_sub(1);
            PopupOutcome::Pending
        }
        KeyCode::Right => {
            input.cursor = (input.cursor + 1).min(input.value.len());
            PopupOutcome::Pending
        }
        KeyCode::Char(c) if key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT => {
            if input.value.len() < 128 {
                input.value.insert(input.cursor, c);
                input.cursor += 1;
            }
            PopupOutcome::Pending
        }
        _ => PopupOutcome::Pending,
    }
}

fn list_key(list: &mut ListSelect, key: KeyEvent) -> PopupOutcome {
    match key.code {
        KeyCode::Enter => {
            if list.items.is_empty() {
                PopupOutcome::Cancelled
            } else {
                PopupOutcome::Done(PopupValue::Index(list.selected))
            }
        }
        KeyCode::Esc => PopupOutcome::Cancelled,
        KeyCode::Up | KeyCode::Left => {
            list.selected = list.selected.saturating_sub(1);
            PopupOutcome::Pending
        }
        KeyCode::Down | KeyCode::Right => {
            list.selected = (list.selected + 1).min(list.items.len().saturating_sub(1));
            PopupOutcome::Pending
        }
        _ => PopupOutcome::Pending,
    }
}

fn confirm_key(key: KeyEvent) -> PopupOutcome {
    match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => PopupOutcome::Done(PopupValue::Yes),
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => PopupOutcome::Cancelled,
        _ => PopupOutcome::Pending,
    }
}

pub fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    Rect::new(x, y, width, height)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyModifiers;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::empty())
    }

    #[test]
    fn text_input_edits_and_confirms() {
        let mut popup = Popup::Text(TextInput::new("Name", "ab"));
        assert_eq!(popup.handle_key(key(KeyCode::Left)), PopupOutcome::Pending);
        assert_eq!(popup.handle_key(key(KeyCode::Char('X'))), PopupOutcome::Pending);
        assert_eq!(popup.handle_key(key(KeyCode::Enter)), PopupOutcome::Done(PopupValue::Text("aXb".to_string())));
    }

    #[test]
    fn list_select_moves_and_picks() {
        let mut popup = Popup::List(ListSelect::new("Pick", vec!["a".to_string(), "b".to_string()]));
        assert_eq!(popup.handle_key(key(KeyCode::Down)), PopupOutcome::Pending);
        assert_eq!(popup.handle_key(key(KeyCode::Enter)), PopupOutcome::Done(PopupValue::Index(1)));
        let mut popup = Popup::List(ListSelect::new("Pick", vec![]));
        assert_eq!(popup.handle_key(key(KeyCode::Enter)), PopupOutcome::Cancelled);
    }

    #[test]
    fn confirm_accepts_yes_and_no() {
        let mut popup = Popup::Confirm(Confirm { message: "sure?".to_string() });
        assert_eq!(popup.handle_key(key(KeyCode::Char('y'))), PopupOutcome::Done(PopupValue::Yes));
        let mut popup = Popup::Confirm(Confirm { message: "sure?".to_string() });
        assert_eq!(popup.handle_key(key(KeyCode::Esc)), PopupOutcome::Cancelled);
    }
}
