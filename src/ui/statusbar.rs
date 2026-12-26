use ratatui::{
    Frame,
    layout::Rect,
    style::Stylize,
    text::{Line, Span},
    widgets::Paragraph,
};

use super::theme::{INACTIVE_STYLE, MAIN_COLOR};

const KEY_HINTS: &[(&str, &str)] = &[
    ("Esc", "quit"),
    ("Tab", "focus pane"),
    ("↑↓", "select"),
    ("^B", "toggle scenarios"),
];

pub fn render(frame: &mut Frame, area: Rect) {
    let spans = KEY_HINTS.iter().flat_map(|(key, desc)| {
        [
            Span::raw(" "),
            Span::from(*key).fg(MAIN_COLOR).bold(),
            Span::styled(format!(": {desc} "), INACTIVE_STYLE),
        ]
    });
    frame.render_widget(Paragraph::new(Line::from_iter(spans)), area);
}
