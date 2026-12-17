use ratatui::{Frame, layout::Rect};

use super::pane_block;

pub fn render(frame: &mut Frame, area: Rect, focused: bool) {
    let block = pane_block("Request / Response", focused);
    frame.render_widget(block, area);
}
