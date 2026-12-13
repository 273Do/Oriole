mod detail;
mod flow;
mod scenarios;
mod statusbar;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppLayout {
    pub scenarios: Rect,
    pub flow: Rect,
    pub detail: Rect,
    pub statusbar: Rect,
}

impl AppLayout {
    pub fn new(area: Rect) -> Self {
        let [main, statusbar] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(area);
        let [scenarios, right] =
            Layout::horizontal([Constraint::Percentage(30), Constraint::Fill(1)]).areas(main);
        let [flow, detail] =
            Layout::vertical([Constraint::Percentage(70), Constraint::Fill(1)]).areas(right);

        Self {
            scenarios,
            flow,
            detail,
            statusbar,
        }
    }
}

pub fn render(frame: &mut Frame) {
    let layout = AppLayout::new(frame.area());

    scenarios::render(frame, layout.scenarios);
    flow::render(frame, layout.flow);
    detail::render(frame, layout.detail);
    statusbar::render(frame, layout.statusbar);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_splits_screen_into_panes() {
        let layout = AppLayout::new(Rect::new(0, 0, 100, 41));

        assert_eq!(layout.statusbar, Rect::new(0, 40, 100, 1));
        assert_eq!(layout.scenarios, Rect::new(0, 0, 30, 40));
        assert_eq!(layout.flow, Rect::new(30, 0, 70, 28));
        assert_eq!(layout.detail, Rect::new(30, 28, 70, 12));
    }
}
