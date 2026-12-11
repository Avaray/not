use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};

use crate::tui::app::View;
use crate::tui::palette;
use crate::tui::popup::centered;

pub fn help_lines(view: View) -> Vec<(&'static str, &'static str)> {
    let mut lines = vec![("1 / 2 / 3", "Manager / Create / Library"), ("?", "this help"), ("q (Q in Create)", "quit")];
    match view {
        View::Manager => lines.extend([("Tab", "Commands / Melodies"), ("↑↓ / /", "move / filter"), ("Enter", "edit melody"), ("Space / p", "preview"), ("m / o", "remap melody / overrides"), ("a / d / Del", "add / duplicate / delete"), ("e / r / i", "export JSON / WAV / import")]),
        View::Create => lines.extend([
            ("Tab", "steps / tracker / transport / pads"),
            ("Enter (steps)", "track voice editor"),
            ("a-l / Shift", "write note / hear only (steps)"),
            ("t / m / z x", "tie / mute track / octave (steps)"),
            ("g (steps)", "grid 1/16 / 1/32 / 1/8"),
            ("QWER…", "play pads (pads focus)"),
            ("Enter", "edit selected pad"),
            ("t / T", "apply / save kit preset"),
            ("M", "mood scales"),
            ("- = _ +", "transpose semitone / octave"),
            ("R", "record (press again or release)"),
            ("u", "recording quantize on/off"),
            ("Ins / Del / ^D", "add / delete / duplicate event"),
            ("[ ] + - , .", "move / length / pad"),
            ("g / v", "snap grid / multi-select"),
            ("Space / l", "play-stop / loop"),
            ("^S ^Z ^Y", "save / undo / redo"),
            ("n / N / D", "rename / new melody / edit description"),
        ]),
        View::Library => lines.extend([("Tab", "melodies / presets / sounds"), ("Enter", "open melody / apply preset / load sound"), ("Space / p", "preview melody / strum preset / play sound"), ("u", "copy to my library"), ("a", "apply preset to open melody"), ("l", "load sound to selected pad")]),
    }
    lines
}

pub fn render(frame: &mut Frame, area: Rect, view: View) {
    let lines = help_lines(view);
    let height = (lines.len() + 4) as u16;
    let popup = centered(area, 54, height);
    frame.render_widget(Clear, popup);
    let text: Vec<Line> = lines.into_iter().map(|(keys, action)| Line::from(vec![ratatui::text::Span::styled(format!("{keys:<14}"), palette::accent()), ratatui::text::Span::raw(action)])).collect();
    let widget = Paragraph::new(Text::from(text)).block(Block::default().title("Help (?)").borders(Borders::ALL));
    frame.render_widget(widget, popup);
}
