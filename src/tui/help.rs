use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};

use crate::tui::app::View;
use crate::tui::palette;
use crate::tui::popup::centered;

pub fn help_lines(view: View, studio: bool) -> Vec<(&'static str, &'static str)> {
    let mut lines = vec![("1 / 2 / 3", "Manager / Create / Library"), ("?", "this help"), ("q (Q in Create)", "quit")];
    let studio = studio && view == View::Create;
    match view {
        View::Manager => lines.extend([("Tab", "Commands / Melodies"), ("↑↓ / /", "move / filter"), ("Enter", "edit melody"), ("Space / p", "preview"), ("m / o", "remap melody / overrides"), ("a / d / Del", "add / duplicate / delete"), ("e / r / i", "export JSON / WAV / import"), ("wheel", "scroll table / popups")]),
        View::Create => lines.extend([
            ("Tab", "steps / tracker / transport"),
            ("Enter (steps)", "track voice editor"),
            ("a-l / Shift", "write note / hear only (steps)"),
            ("t / m / z x", "tie / mute track / octave (steps)"),
            ("g (steps)", "grid 1/16 / 1/32 / 1/8"),
            ("- = _ +", "transpose semitone / octave"),
            ("Ins / Del / ^D", "add / delete / duplicate event"),
            ("[ ] + - , .", "move / length / voice"),
            ("g / v", "snap grid / multi-select"),
            ("Space / l", "play-stop / loop"),
            ("^S ^Z ^Y", "save / undo / redo"),
            ("c", "clear all notes (undoable)"),
            ("p", "track options (voice, sound, name, color, mute, clear, add/remove)"),
            ("Esc", "back to Manager"),
            ("n / N / D", "rename / new melody / edit description"),
            ("e / r / i", "export JSON / WAV (folder picker) / import"),
            ("wheel", "scroll popups"),
        ]),
        View::Library => lines.extend([("Tab", "melodies / sounds"), ("Enter", "open melody / preview sound"), ("Space / p", "preview"), ("u", "copy to my library"), ("t", "send sound to track"), ("wheel", "scroll list")]),
    }
    if studio {
        for (keys, action) in lines.iter_mut().skip(3) {
            if *keys == "Tab" {
                *action = "open panel / next panel";
            } else if *keys == "Enter (steps)" {
                *action = "voice panel, then track editor";
            }
        }
        lines.extend([("Esc", "close panel, then back to Manager"), ("[ ] / v", "cycle panels / tracker panel"), ("click / drag", "paint note / draw-erase on grid"), ("panels", "clickable transport, piano, voice, song")]);
    }
    lines
}

pub fn render(frame: &mut Frame, area: Rect, view: View, studio: bool) {
    let lines = help_lines(view, studio);
    let height = (lines.len() + 4) as u16;
    let popup = centered(area, 68, height);
    frame.render_widget(Clear, popup);
    let text: Vec<Line> = lines.into_iter().map(|(keys, action)| Line::from(vec![ratatui::text::Span::raw(" "), ratatui::text::Span::styled(format!("{keys:<14}"), palette::accent()), ratatui::text::Span::raw("  "), ratatui::text::Span::raw(action)])).collect();
    let widget = Paragraph::new(Text::from(text)).block(Block::default().title("Help (?)").borders(Borders::ALL));
    frame.render_widget(widget, popup);
}
