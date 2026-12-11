use crate::model::InstrumentId;
use ratatui::style::{Color, Modifier, Style};

pub fn instrument_color(id: InstrumentId) -> Color {
    match id {
        InstrumentId::Blip => Color::Rgb(0xE8, 0xE8, 0xE8),
        InstrumentId::Bell => Color::Rgb(0xFF, 0x3B, 0x30),
        InstrumentId::Click => Color::Rgb(0xA8, 0xA8, 0xA8),
        InstrumentId::Kick => Color::Rgb(0xFF, 0xB0, 0x2E),
        InstrumentId::Hat => Color::Rgb(0x9D, 0xF2, 0xFF),
        InstrumentId::Chirp => Color::Rgb(0xC7, 0x7D, 0xFF),
        InstrumentId::Static => Color::Rgb(0x7D, 0xE8, 0x6B),
        InstrumentId::Glitch => Color::Rgb(0xFF, 0x7A, 0xD9),
        InstrumentId::Square => Color::Rgb(0xFF, 0xE1, 0x4D),
        InstrumentId::Triangle => Color::Rgb(0x53, 0xE0, 0xFF),
        InstrumentId::Snare => Color::Rgb(0xFF, 0x9E, 0x6B),
        InstrumentId::Zap => Color::Rgb(0xFF, 0x2E, 0x88),
        InstrumentId::FmBass => Color::Rgb(0x9E, 0x7D, 0xFF),
        InstrumentId::Brass => Color::Rgb(0xFF, 0xC2, 0x4D),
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
