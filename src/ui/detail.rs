use ratatui::{Frame, layout::Rect, widgets::Block};

pub fn render(frame: &mut Frame, area: Rect) {
    let block = Block::bordered().title(" Request / Response ");
    frame.render_widget(block, area);
}
