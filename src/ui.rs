mod detail;
mod flow;
mod scenarios;
mod statusbar;
mod theme;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    widgets::Block,
};

use self::theme::{INACTIVE_STYLE, MAIN_COLOR};
use crate::app::{ActivePane, App};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppLayout {
    pub scenarios: Option<Rect>,
    pub flow: Rect,
    pub detail: Rect,
    pub statusbar: Rect,
}

impl AppLayout {
    pub fn new(area: Rect, scenarios_collapsed: bool) -> Self {
        let [main, statusbar] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(area);
        let (scenarios, right) = if scenarios_collapsed {
            (None, main)
        } else {
            let [scenarios, right] =
                Layout::horizontal([Constraint::Percentage(30), Constraint::Fill(1)]).areas(main);
            (Some(scenarios), right)
        };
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

pub fn render(frame: &mut Frame, app: &App) {
    let layout = AppLayout::new(frame.area(), app.scenarios_collapsed);
    let focused = |pane: ActivePane| app.active_pane == pane;

    if let Some(area) = layout.scenarios {
        scenarios::render(frame, area, app, focused(ActivePane::Scenarios));
    }
    flow::render(frame, layout.flow, focused(ActivePane::Flow));
    detail::render(frame, layout.detail, focused(ActivePane::Detail));
    statusbar::render(frame, layout.statusbar, app);
}

fn pane_block(title: &str, focused: bool) -> Block<'_> {
    let border_style = if focused {
        Style::new().fg(MAIN_COLOR)
    } else {
        INACTIVE_STYLE
    };
    Block::bordered()
        .title(format!(" {title} "))
        .border_style(border_style)
}

#[cfg(test)]
mod tests {
    use ratatui::style::Modifier;

    use super::*;

    #[test]
    fn layout_splits_screen_into_panes() {
        let layout = AppLayout::new(Rect::new(0, 0, 100, 41), false);

        assert_eq!(layout.statusbar, Rect::new(0, 40, 100, 1));
        assert_eq!(layout.scenarios, Some(Rect::new(0, 0, 30, 40)));
        assert_eq!(layout.flow, Rect::new(30, 0, 70, 28));
        assert_eq!(layout.detail, Rect::new(30, 28, 70, 12));
    }

    #[test]
    fn collapsed_scenarios_gives_full_width_to_right_side() {
        let layout = AppLayout::new(Rect::new(0, 0, 100, 41), true);

        assert_eq!(layout.scenarios, None);
        assert_eq!(layout.flow, Rect::new(0, 0, 100, 28));
        assert_eq!(layout.detail, Rect::new(0, 28, 100, 12));
        assert_eq!(layout.statusbar, Rect::new(0, 40, 100, 1));
    }

    #[test]
    fn focused_pane_has_highlighted_border() {
        use ratatui::{Terminal, backend::TestBackend};

        let mut terminal = Terminal::new(TestBackend::new(100, 41)).unwrap();
        let mut app = App::new(crate::loader::test_document());
        app.active_pane = ActivePane::Flow;

        terminal.draw(|frame| render(frame, &app)).unwrap();

        let layout = AppLayout::new(Rect::new(0, 0, 100, 41), false);
        let buffer = terminal.backend().buffer();

        let corner = |area: Rect| &buffer[(area.x, area.y)];
        assert_eq!(corner(layout.flow).fg, MAIN_COLOR);
        assert!(!corner(layout.flow).modifier.contains(Modifier::DIM));
        assert!(
            corner(layout.scenarios.unwrap())
                .modifier
                .contains(Modifier::DIM)
        );
        assert!(corner(layout.detail).modifier.contains(Modifier::DIM));
    }

    #[test]
    fn statusbar_keys_are_bold_main_color() {
        use ratatui::{Terminal, backend::TestBackend};

        let mut terminal = Terminal::new(TestBackend::new(100, 41)).unwrap();
        terminal
            .draw(|frame| render(frame, &App::new(crate::loader::test_document())))
            .unwrap();

        let statusbar = AppLayout::new(Rect::new(0, 0, 100, 41), false).statusbar;
        let buffer = terminal.backend().buffer();
        let key = &buffer[(statusbar.x + 1, statusbar.y)];
        let desc = &buffer[(statusbar.x + 4, statusbar.y)];

        assert_eq!(key.symbol(), "E");
        assert_eq!(key.fg, MAIN_COLOR);
        assert!(key.modifier.contains(Modifier::BOLD));
        assert_eq!(desc.symbol(), ":");
        assert!(desc.modifier.contains(Modifier::DIM));
    }
}
