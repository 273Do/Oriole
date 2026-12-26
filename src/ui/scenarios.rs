use std::path::Path;

use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{List, ListItem, ListState},
};

use super::{
    pane_block,
    theme::{INACTIVE_STYLE, MAIN_COLOR},
};
use crate::app::App;

pub fn render(frame: &mut Frame, area: Rect, app: &App, focused: bool) {
    let doc = &app.document;
    let all = ListItem::new(Line::raw(" All"));
    let project = item(&doc.project.name, &doc.project.file);
    let scenarios = doc.scenarios.iter().map(|s| item(&s.name, &s.file));
    let items = [all, project].into_iter().chain(scenarios);

    let highlight = Style::new().fg(MAIN_COLOR).bold();

    let list = List::new(items)
        .block(pane_block("Scenarios", focused))
        .highlight_style(highlight)
        .highlight_symbol(">");
    frame.render_stateful_widget(
        list,
        area,
        &mut ListState::default().with_selected(Some(app.scenarios.selected_index(doc))),
    );
}

fn item<'a>(name: &'a str, file: &Path) -> ListItem<'a> {
    let file = file
        .file_name()
        .map(|f| f.to_string_lossy().into_owned())
        .unwrap_or_default();
    ListItem::new(Line::from(vec![
        Span::raw(format!(" {name} ")),
        Span::styled(file, INACTIVE_STYLE),
    ]))
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend};

    use super::*;

    #[test]
    fn lists_all_project_then_scenarios_and_highlights_selection() {
        let mut app = App::new(crate::loader::test_document());
        app.document.project.file = "examples/oriole.yml".into();
        app.document.scenarios[0].file = "examples/oriole/s.yml".into();
        app.scenarios.selected_id = Some(app.document.scenarios[0].id);

        let mut terminal = Terminal::new(TestBackend::new(30, 6)).unwrap();
        terminal
            .draw(|frame| render(frame, frame.area(), &app, true))
            .unwrap();

        let buffer = terminal.backend().buffer();
        let row = |y: u16| (0..30).map(|x| buffer[(x, y)].symbol()).collect::<String>();
        assert!(row(1).contains("All"), "{:?}", row(1));
        assert!(row(2).contains("test oriole.yml"), "{:?}", row(2));
        assert!(row(3).contains("> s s.yml"), "{:?}", row(3));
        assert!(!row(1).contains('>'), "only the selected row has `>`");
        assert_eq!(buffer[(2, 3)].fg, MAIN_COLOR, "selected row is highlighted");
        assert_ne!(buffer[(2, 1)].fg, MAIN_COLOR);
    }
}
