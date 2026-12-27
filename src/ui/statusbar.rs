use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::{Line, Span},
};

use super::theme::{INACTIVE_STYLE, MAIN_COLOR};
use crate::app::{ActivePane, App};

type KeyHint = (&'static str, &'static str);

const GLOBAL_KEY_HINTS: &[KeyHint] = &[
    ("Esc", "quit"),
    ("Tab", "focus pane"),
    ("^B", "toggle scenarios"),
];

const SCENARIOS_KEY_HINTS: &[KeyHint] = &[("↑↓", "select")];

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    let [left, right] = Layout::horizontal([Constraint::Fill(1); 2]).areas(area);

    frame.render_widget(hint_line(GLOBAL_KEY_HINTS), left);
    frame.render_widget(
        hint_line(pane_key_hints(app.active_pane)).right_aligned(),
        right,
    );
}

fn pane_key_hints(pane: ActivePane) -> &'static [KeyHint] {
    match pane {
        ActivePane::Scenarios => SCENARIOS_KEY_HINTS,
        ActivePane::Flow | ActivePane::Detail => &[],
    }
}

fn hint_line(hints: &[KeyHint]) -> Line<'static> {
    hints
        .iter()
        .flat_map(|(key, desc)| {
            [
                Span::raw(" "),
                Span::from(*key).fg(MAIN_COLOR).bold(),
                Span::styled(format!(": {desc} "), INACTIVE_STYLE),
            ]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend};

    use super::*;

    fn halves(app: &App) -> (String, String) {
        let mut terminal = Terminal::new(TestBackend::new(60, 1)).unwrap();
        terminal
            .draw(|frame| render(frame, frame.area(), app))
            .unwrap();
        let buffer = terminal.backend().buffer();
        let text = |xs: std::ops::Range<u16>| xs.map(|x| buffer[(x, 0)].symbol()).collect();
        (text(0..30), text(30..60))
    }

    #[test]
    fn global_hints_left_and_pane_hints_right() {
        let app = App::new(crate::loader::test_document());
        let (left, right) = halves(&app);

        assert!(left.contains("Esc: quit"), "{left:?}");
        assert!(!left.contains("select"), "{left:?}");
        assert!(right.trim_end().ends_with("↑↓: select"), "{right:?}");
    }

    #[test]
    fn pane_hints_follow_focus() {
        let mut app = App::new(crate::loader::test_document());
        app.active_pane = ActivePane::Flow;
        let (_, right) = halves(&app);

        assert_eq!(right.trim(), "", "Flow has no pane-specific keys yet");
    }
}
