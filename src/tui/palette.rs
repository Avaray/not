use crate::model::InstrumentId;
use ratatui::style::{Color, Modifier, Style};

pub fn instrument_color(id: InstrumentId) -> Color {
    match id {
        InstrumentId::Beep => Color::Rgb(0x9D, 0xF2, 0xFF),
        InstrumentId::Scanner => Color::Rgb(0x53, 0xE0, 0xFF),
        InstrumentId::Droid => Color::Rgb(0xC7, 0x7D, 0xFF),
        InstrumentId::Servo => Color::Rgb(0xFF, 0xB0, 0x2E),
        InstrumentId::Chip => Color::Rgb(0xFF, 0xE1, 0x4D),
        InstrumentId::Amiga => Color::Rgb(0x7D, 0xE8, 0x6B),
        InstrumentId::Buzz => Color::Rgb(0xFF, 0x5A, 0x5A),
        InstrumentId::Thump => Color::Rgb(0xFF, 0x7A, 0xD9),
    }
}

pub fn instrument_style(id: InstrumentId) -> Style {
    Style::default().fg(instrument_color(id)).add_modifier(Modifier::BOLD)
}

pub fn dim() -> Style {
    Style::default().add_modifier(Modifier::DIM)
}

pub fn selected() -> Style {
    Style::default().add_modifier(Modifier::REVERSED)
}

pub fn accent() -> Style {
    Style::default().fg(Color::Rgb(0x53, 0xE0, 0xFF)).add_modifier(Modifier::BOLD)
}

pub fn warn() -> Style {
    Style::default().fg(Color::Rgb(0xFF, 0xB0, 0x2E)).add_modifier(Modifier::BOLD)
}

pub fn error() -> Style {
    Style::default().fg(Color::Rgb(0xFF, 0x5A, 0x5A)).add_modifier(Modifier::BOLD)
}

pub fn ok() -> Style {
    Style::default().fg(Color::Rgb(0x7D, 0xE8, 0x6B)).add_modifier(Modifier::BOLD)
}
