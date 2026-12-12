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
        InstrumentId::Squelch => Color::Rgb(0xB0, 0xFF, 0x2E),
        InstrumentId::Tick => Color::Rgb(0xE0, 0xE0, 0xE0),
        InstrumentId::Shimmer => Color::Rgb(0x7D, 0xDF, 0xFF),
        InstrumentId::Pulse => Color::Rgb(0xFF, 0x6B, 0x6B),
        InstrumentId::Robot => Color::Rgb(0xC0, 0xC0, 0xFF),
        InstrumentId::Riser => Color::Rgb(0xFF, 0xF3, 0xA3),
        InstrumentId::Lead => Color::Rgb(0x00, 0xD9, 0xFF),
        InstrumentId::Growl => Color::Rgb(0x7A, 0x4D, 0xFF),
        InstrumentId::Dub => Color::Rgb(0x4D, 0xFF, 0xB0),
        InstrumentId::Crack => Color::Rgb(0xFF, 0xB3, 0x7D),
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

/// Custom track accent colors, picked by index in the track menu.
pub const TRACK_COLORS: [(Color, &str); 8] = [(Color::Rgb(0xFF, 0x5A, 0x5A), "red"), (Color::Rgb(0xFF, 0x9E, 0x2E), "orange"), (Color::Rgb(0xFF, 0xE1, 0x4D), "yellow"), (Color::Rgb(0x7D, 0xE8, 0x6B), "green"), (Color::Rgb(0x53, 0xE0, 0xFF), "cyan"), (Color::Rgb(0x5A, 0x8D, 0xFF), "blue"), (Color::Rgb(0xC7, 0x7D, 0xFF), "purple"), (Color::Rgb(0xFF, 0x7A, 0xD9), "pink")];

pub fn track_color(index: u8) -> Color {
    track_palette().get(index as usize).copied().unwrap_or(Color::Reset)
}

/// Full track palette: the 8 classic colors first (saved files index into
/// these), then a generated rainbow. 60 entries, indexed 0..60.
pub fn track_palette() -> Vec<Color> {
    let mut out: Vec<Color> = TRACK_COLORS.iter().map(|(color, _)| *color).collect();
    for k in 0..52 {
        let hue = k as f32 * 360.0 / 52.0;
        let light = if k % 2 == 0 { 0.55 } else { 0.72 };
        out.push(hsl_to_rgb(hue, 0.8, light));
    }
    out
}

fn hsl_to_rgb(hue: f32, sat: f32, light: f32) -> Color {
    let c = (1.0 - (2.0 * light - 1.0).abs()) * sat;
    let h = (hue % 360.0) / 60.0;
    let x = c * (1.0 - ((h % 2.0) - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = light - c / 2.0;
    Color::Rgb(((r + m) * 255.0) as u8, ((g + m) * 255.0) as u8, ((b + m) * 255.0) as u8)
}
