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
    /// First visible row; interior mutability because render borrows shared.
    offset: std::cell::Cell<usize>,
    /// Visible rows on the last render (for page jumps).
    page: std::cell::Cell<usize>,
}

impl ListSelect {
    pub fn new(title: &str, items: Vec<String>) -> Self {
        Self { title: title.to_string(), items, selected: 0, offset: std::cell::Cell::new(0), page: std::cell::Cell::new(10) }
    }

    /// Scroll window so the selection stays visible; returns the offset.
    fn follow(&self, visible: usize) -> usize {
        let visible = visible.max(1);
        self.page.set(visible);
        let mut offset = self.offset.get();
        if self.selected < offset {
            offset = self.selected;
        } else if self.selected >= offset + visible {
            offset = self.selected + 1 - visible;
        }
        offset = offset.min(self.items.len().saturating_sub(visible));
        self.offset.set(offset);
        offset
    }
}

#[derive(Debug, Clone)]
pub struct Confirm {
    pub message: String,
}

/// Where a folder picker opens: the folder the TUI was launched from.
pub fn export_start_dir() -> std::path::PathBuf {
    std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("/"))
}

/// Folder choice for the WAV export picker: save in the shown folder, go to
/// its parent, or descend into one of its subfolders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DirPick {
    SaveHere,
    Parent,
    Dir(std::path::PathBuf),
}

/// Items + subfolders of `dir` for a folder-picker list. Row 0 saves in
/// `dir` itself, row 1 (when a parent exists) goes up, the rest descend.
/// Files are not listed; unreadable folders list as empty.
pub fn dir_listing(dir: &std::path::Path) -> (Vec<String>, Vec<std::path::PathBuf>) {
    let mut subdirs: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                subdirs.push(path);
            }
        }
    }
    subdirs.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default());
    let mut items = vec![format!("[ Save here ] {}", short_dir(dir))];
    if dir.parent().is_some() {
        items.push("[ .. ] parent folder".to_string());
    }
    for sub in &subdirs {
        let name = sub.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| sub.display().to_string());
        items.push(format!("{name}/"));
    }
    (items, subdirs)
}

/// Resolve a folder-picker row to its action (see `dir_listing` layout).
pub fn dir_pick(dir: &std::path::Path, subdirs: &[std::path::PathBuf], index: usize) -> Option<DirPick> {
    if index == 0 {
        return Some(DirPick::SaveHere);
    }
    let offset = if dir.parent().is_some() {
        if index == 1 {
            return Some(DirPick::Parent);
        }
        2
    } else {
        1
    };
    subdirs.get(index.checked_sub(offset)?).cloned().map(DirPick::Dir)
}

/// Validate a WAV file name typed after picking the folder: a bare name,
/// never a path. A missing `.wav` extension is appended.
pub fn wav_file_name(input: &str) -> Option<String> {
    let name = input.trim();
    if name.is_empty() || name == "." || name == ".." || name == ".wav" || name.contains('/') || name.contains('\\') {
        return None;
    }
    if name.to_lowercase().ends_with(".wav") {
        Some(name.to_string())
    } else if let Some(stem) = name.strip_suffix('.') {
        Some(format!("{stem}.wav"))
    } else {
        Some(format!("{name}.wav"))
    }
}

fn short_dir(dir: &std::path::Path) -> String {
    let shown = dir.display().to_string();
    if shown.chars().count() <= 36 {
        shown
    } else {
        let tail: String = shown.chars().rev().take(35).collect::<String>().chars().rev().collect();
        format!("…{tail}")
    }
}

/// Clickable color grid: cell 0 is auto (follows the instrument),
/// cells 1..=N are palette colors (index + 1, like the old color list).
#[derive(Debug, Clone)]
pub struct PaletteSelect {
    pub title: String,
    pub selected: usize,
}

impl PaletteSelect {
    pub const COLS: usize = 12;
    pub const CELL_W: u16 = 4;

    pub fn new(title: &str, selected: usize) -> Self {
        Self { title: title.to_string(), selected }
    }

    pub fn cells() -> usize {
        palette::track_palette().len() + 1
    }

    pub fn rows() -> usize {
        Self::cells().div_ceil(Self::COLS)
    }
}

#[derive(Debug, Clone)]
pub enum Popup {
    Text(TextInput),
    List(ListSelect),
    Confirm(Confirm),
    Palette(PaletteSelect),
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
            Popup::Palette(grid) => palette_key(grid, key),
        }
    }

    /// Mouse wheel over a list popup moves the selection; the view follows
    /// on the next render. Never picks — only a click or Enter does that.
    /// Returns true when the popup consumed the scroll.
    pub fn handle_scroll(&mut self, up: bool) -> bool {
        let Popup::List(list) = self else { return false };
        if list.items.is_empty() {
            return true;
        }
        const STEP: usize = 3;
        list.selected = if up { list.selected.saturating_sub(STEP) } else { (list.selected + STEP).min(list.items.len() - 1) };
        true
    }

    /// Mouse clicks inside palette and list popups pick at once.
    pub fn handle_mouse(&mut self, area: Rect, col: u16, row: u16) -> PopupOutcome {
        let popup = centered(area, 52, self.height());
        match self {
            Popup::Palette(grid) => {
                let Some(cell) = palette_cell_hit(popup, col, row) else { return PopupOutcome::Pending };
                grid.selected = cell;
                PopupOutcome::Done(PopupValue::Index(cell))
            }
            Popup::List(list) => {
                let inner = crate::tui::inner_pad(popup);
                if row < inner.y || row >= inner.y + inner.height || col < inner.x || col >= inner.x + inner.width {
                    return PopupOutcome::Pending;
                }
                let i = list.follow(inner.height as usize) + (row - inner.y) as usize;
                if i >= list.items.len() {
                    return PopupOutcome::Pending;
                }
                list.selected = i;
                PopupOutcome::Done(PopupValue::Index(i))
            }
            Popup::Confirm(_) => {
                // " [y]es / [n]o" sits on the third content row.
                if row != popup.y + 3 {
                    return PopupOutcome::Pending;
                }
                let dx = col.saturating_sub(popup.x + 1);
                if (1..=5).contains(&dx) {
                    PopupOutcome::Done(PopupValue::Yes)
                } else if (9..=12).contains(&dx) {
                    PopupOutcome::Cancelled
                } else {
                    PopupOutcome::Pending
                }
            }
            _ => PopupOutcome::Pending,
        }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        let popup_area = centered(area, 52, self.height());
        frame.render_widget(Clear, popup_area);
        match self {
            Popup::Text(input) => {
                let text = format!(" {}▌", input.value);
                let widget = Paragraph::new(text).block(Block::default().title(input.title.as_str()).borders(Borders::ALL).border_style(palette::accent()));
                frame.render_widget(widget, popup_area);
            }
            Popup::List(list) => {
                let inner = crate::tui::inner_pad(popup_area);
                let offset = list.follow(inner.height as usize);
                let items: Vec<ListItem> = list
                    .items
                    .iter()
                    .enumerate()
                    .skip(offset)
                    .take(inner.height as usize)
                    .map(|(i, item)| {
                        let style = if i == list.selected { palette::selected() } else { Style::default() };
                        ListItem::new(item.as_str()).style(style)
                    })
                    .collect();
                let total = list.items.len();
                let title = if total > items.len() { format!("{} ({}/{total})", list.title, list.selected + 1) } else { list.title.clone() };
                frame.render_widget(Block::default().title(title).borders(Borders::ALL).border_style(palette::accent()), popup_area);
                frame.render_widget(List::new(items), inner);
            }
            Popup::Confirm(confirm) => {
                let text = format!(" {}\n\n [y]es / [n]o", confirm.message);
                let widget = Paragraph::new(text).block(Block::default().title("Confirm").borders(Borders::ALL).border_style(palette::warn()));
                frame.render_widget(widget, popup_area);
            }
            Popup::Palette(grid) => render_palette(frame, popup_area, grid),
        }
    }

    fn height(&self) -> u16 {
        match self {
            Popup::Text(_) => 3,
            Popup::List(list) => (list.items.len() as u16 + 2).clamp(5, 20),
            Popup::Confirm(_) => 6,
            Popup::Palette(_) => PaletteSelect::rows() as u16 + 4,
        }
    }
}

fn palette_key(grid: &mut PaletteSelect, key: KeyEvent) -> PopupOutcome {
    let last = PaletteSelect::cells() - 1;
    match key.code {
        KeyCode::Enter => PopupOutcome::Done(PopupValue::Index(grid.selected.min(last))),
        KeyCode::Esc => PopupOutcome::Cancelled,
        KeyCode::Left => {
            grid.selected = grid.selected.saturating_sub(1);
            PopupOutcome::Pending
        }
        KeyCode::Right => {
            grid.selected = (grid.selected + 1).min(last);
            PopupOutcome::Pending
        }
        KeyCode::Up => {
            grid.selected = grid.selected.saturating_sub(PaletteSelect::COLS);
            PopupOutcome::Pending
        }
        KeyCode::Down => {
            grid.selected = (grid.selected + PaletteSelect::COLS).min(last);
            PopupOutcome::Pending
        }
        _ => PopupOutcome::Pending,
    }
}

fn palette_cell_hit(popup: Rect, col: u16, row: u16) -> Option<usize> {
    let y0 = popup.y + 2;
    if row < y0 || row >= y0 + PaletteSelect::rows() as u16 {
        return None;
    }
    let x0 = popup.x + 2;
    if col < x0 {
        return None;
    }
    let c = (col - x0) as usize / PaletteSelect::CELL_W as usize;
    if c >= PaletteSelect::COLS {
        return None;
    }
    let cell = (row - y0) as usize * PaletteSelect::COLS + c;
    (cell < PaletteSelect::cells()).then_some(cell)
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
        KeyCode::PageUp => {
            list.selected = list.selected.saturating_sub(list.page.get().max(1));
            PopupOutcome::Pending
        }
        KeyCode::PageDown => {
            list.selected = (list.selected + list.page.get().max(1)).min(list.items.len().saturating_sub(1));
            PopupOutcome::Pending
        }
        KeyCode::Home => {
            list.selected = 0;
            PopupOutcome::Pending
        }
        KeyCode::End => {
            list.selected = list.items.len().saturating_sub(1);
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

fn render_palette(frame: &mut Frame, popup: Rect, grid: &PaletteSelect) {
    use ratatui::style::{Color, Modifier};
    use ratatui::text::{Line, Span};
    let colors = palette::track_palette();
    let selected = grid.selected.min(PaletteSelect::cells() - 1);
    let mut lines = Vec::new();
    let preview = match selected.checked_sub(1).and_then(|i| colors.get(i)) {
        Some(color) => Span::styled("      ", Style::default().bg(*color)),
        None => Span::styled(" auto ", palette::dim()),
    };
    lines.push(Line::from(vec![Span::raw(" selected: "), preview]));
    for r in 0..PaletteSelect::rows() {
        let mut spans = vec![Span::raw(" ")];
        for c in 0..PaletteSelect::COLS {
            let cell = r * PaletteSelect::COLS + c;
            if cell >= PaletteSelect::cells() {
                break;
            }
            let is_sel = cell == selected;
            if cell == 0 {
                let style = if is_sel { palette::selected() } else { palette::dim() };
                spans.push(Span::styled(" -- ", style));
            } else if let Some(color) = colors.get(cell - 1) {
                let style = if is_sel { Style::default().bg(*color).fg(Color::White).add_modifier(Modifier::BOLD) } else { Style::default().bg(*color) };
                spans.push(Span::styled(if is_sel { " >< " } else { "    " }, style));
            }
        }
        lines.push(Line::from(spans));
    }
    lines.push(Line::from(Span::styled(" arrows · Enter picks · Esc cancels · click picks", palette::dim())));
    let widget = Paragraph::new(lines).block(Block::default().title(grid.title.as_str()).borders(Borders::ALL).border_style(palette::accent()));
    frame.render_widget(widget, popup);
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
    fn list_select_scrolls_and_pages() {
        let items: Vec<String> = (0..200).map(|i| format!("item{i}")).collect();
        let mut list = ListSelect::new("Pick", items);
        assert_eq!(list.follow(18), 0);
        list.selected = 50;
        assert_eq!(list.follow(18), 33, "selection must stay at the bottom edge");
        list.selected = 49;
        assert_eq!(list.follow(18), 33, "scrolling up keeps the window stable");
        list.selected = 0;
        assert_eq!(list.follow(18), 0);
        list.selected = 199;
        assert_eq!(list.follow(18), 182, "last page clamps to the end");
        // Page keys move by the last rendered page (18 rows).
        let mut popup = Popup::List(list);
        assert_eq!(popup.handle_key(key(KeyCode::Home)), PopupOutcome::Pending);
        assert_eq!(popup.handle_key(key(KeyCode::PageDown)), PopupOutcome::Pending);
        assert_eq!(popup.handle_key(key(KeyCode::Enter)), PopupOutcome::Done(PopupValue::Index(18)));
        assert_eq!(popup.handle_key(key(KeyCode::End)), PopupOutcome::Pending);
        assert_eq!(popup.handle_key(key(KeyCode::PageUp)), PopupOutcome::Pending);
        assert_eq!(popup.handle_key(key(KeyCode::Enter)), PopupOutcome::Done(PopupValue::Index(181)));
    }

    #[test]
    fn wheel_scrolls_list_without_picking() {
        let items: Vec<String> = (0..200).map(|i| format!("item{i}")).collect();
        let mut popup = Popup::List(ListSelect::new("Pick", items));
        assert!(popup.handle_scroll(false));
        assert!(popup.handle_scroll(false));
        assert_eq!(popup.handle_key(key(KeyCode::Enter)), PopupOutcome::Done(PopupValue::Index(6)));
        let mut popup = Popup::List(ListSelect::new("Pick", vec!["a".to_string()]));
        assert!(popup.handle_scroll(true), "scroll on a short list clamps, still consumed");
        assert!(popup.handle_scroll(false));
        assert_eq!(popup.handle_key(key(KeyCode::Enter)), PopupOutcome::Done(PopupValue::Index(0)));
        let mut popup = Popup::Text(TextInput::new("Name", ""));
        assert!(!popup.handle_scroll(false), "text popups ignore the wheel");
    }

    #[test]
    fn palette_moves_picks_and_clicks() {
        assert_eq!(PaletteSelect::cells(), 61);
        let mut popup = Popup::Palette(PaletteSelect::new("Color", 0));
        assert_eq!(popup.handle_key(key(KeyCode::Right)), PopupOutcome::Pending);
        assert_eq!(popup.handle_key(key(KeyCode::Down)), PopupOutcome::Pending);
        assert_eq!(popup.handle_key(key(KeyCode::Enter)), PopupOutcome::Done(PopupValue::Index(13)));
        let mut popup = Popup::Palette(PaletteSelect::new("Color", 0));
        let area = Rect::new(0, 0, 110, 30);
        let origin = centered(area, 52, popup.height());
        let hit = popup.handle_mouse(area, origin.x + 2 + 3 * 4 + 1, origin.y + 2 + 1);
        assert_eq!(hit, PopupOutcome::Done(PopupValue::Index(15)));
        let mut popup = Popup::Palette(PaletteSelect::new("Color", 0));
        assert_eq!(popup.handle_mouse(area, 0, 0), PopupOutcome::Pending);
    }

    #[test]
    fn dir_listing_lists_only_folders_sorted() {
        let base = std::env::temp_dir().join(format!("not-popup-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("b-dir")).unwrap();
        std::fs::create_dir_all(base.join("A-dir")).unwrap();
        std::fs::write(base.join("file.txt"), "x").unwrap();
        let (items, dirs) = dir_listing(&base);
        assert!(items[0].starts_with("[ Save here ]"), "got: {}", items[0]);
        assert_eq!(items[1], "[ .. ] parent folder");
        assert_eq!(items[2], "A-dir/");
        assert_eq!(items[3], "b-dir/");
        assert_eq!(items.len(), 4, "files must not be listed");
        assert_eq!(dir_pick(&base, &dirs, 0), Some(DirPick::SaveHere));
        assert_eq!(dir_pick(&base, &dirs, 1), Some(DirPick::Parent));
        assert_eq!(dir_pick(&base, &dirs, 2), Some(DirPick::Dir(base.join("A-dir"))));
        assert_eq!(dir_pick(&base, &dirs, 3), Some(DirPick::Dir(base.join("b-dir"))));
        assert_eq!(dir_pick(&base, &dirs, 99), None);
        let root = std::path::Path::new("/");
        assert_eq!(dir_pick(root, &dirs, 1), Some(DirPick::Dir(base.join("A-dir"))), "root has no parent row");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn wav_file_name_appends_extension_and_rejects_paths() {
        assert_eq!(wav_file_name(" demo "), Some("demo.wav".to_string()));
        assert_eq!(wav_file_name("demo.WAV"), Some("demo.WAV".to_string()));
        assert_eq!(wav_file_name("demo."), Some("demo.wav".to_string()));
        assert_eq!(wav_file_name(""), None);
        assert_eq!(wav_file_name(".wav"), None);
        assert_eq!(wav_file_name(".."), None);
        assert_eq!(wav_file_name("a/b"), None);
        assert_eq!(wav_file_name("a\\b"), None);
    }

    #[test]
    fn confirm_accepts_yes_and_no() {
        let mut popup = Popup::Confirm(Confirm { message: "sure?".to_string() });
        assert_eq!(popup.handle_key(key(KeyCode::Char('y'))), PopupOutcome::Done(PopupValue::Yes));
        let mut popup = Popup::Confirm(Confirm { message: "sure?".to_string() });
        assert_eq!(popup.handle_key(key(KeyCode::Esc)), PopupOutcome::Cancelled);
    }

    #[test]
    fn confirm_clicks_hit_yes_and_no() {
        let area = Rect::new(0, 0, 110, 30);
        let origin = centered(area, 52, 6);
        let row = origin.y + 3;
        let mut popup = Popup::Confirm(Confirm { message: "sure?".to_string() });
        assert_eq!(popup.handle_mouse(area, origin.x + 3, row), PopupOutcome::Done(PopupValue::Yes));
        let mut popup = Popup::Confirm(Confirm { message: "sure?".to_string() });
        assert_eq!(popup.handle_mouse(area, origin.x + 11, row), PopupOutcome::Cancelled);
        let mut popup = Popup::Confirm(Confirm { message: "sure?".to_string() });
        assert_eq!(popup.handle_mouse(area, origin.x + 8, row), PopupOutcome::Pending);
        let mut popup = Popup::Confirm(Confirm { message: "sure?".to_string() });
        assert_eq!(popup.handle_mouse(area, origin.x + 3, row + 1), PopupOutcome::Pending);
    }
}
