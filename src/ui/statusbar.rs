use ratatui::{Frame, layout::Rect, style::Stylize, widgets::Paragraph};

pub fn render(frame: &mut Frame, area: Rect) {
    let status = Paragraph::new(" q/Esc: quit  Tab: switch pane").dim();
    frame.render_widget(status, area);
}
