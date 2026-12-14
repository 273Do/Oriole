use ratatui::{
    Frame,
    layout::Rect,
    style::Stylize,
    text::{Line, Span},
    widgets::Paragraph,
};

use super::MAIN_COLOR;

const KEY_HINTS: &[(&str, &str)] = &[("Esc", "quit"), ("Tab", "switch pane")];

pub fn render(frame: &mut Frame, area: Rect) {
    let spans = KEY_HINTS.iter().flat_map(|(key, desc)| {
        [
            Span::raw(" "),
            Span::from(*key).fg(MAIN_COLOR).bold(),
            Span::from(format!(": {desc} ")).dim(),
        ]
    });
    frame.render_widget(Paragraph::new(Line::from_iter(spans)), area);
}
