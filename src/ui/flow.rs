use rataflow::{
    Edge, FitViewOptions, Flow, Node, NodeContent, NodeRenderContext, StepEdge, Sugiyama,
};
use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::{Line, Span, Text},
    widgets::{Block, Padding, Widget},
};

use super::{
    pane_block,
    theme::{ACCENT_STYLE, ACTIVE_STYLE, INACTIVE_STYLE},
};

const PADDING_X: u16 = 1;
const MARK_WIDTH: u16 = 2;

pub fn render(frame: &mut Frame, area: Rect, focused: bool) {
    let block = pane_block("Flow", focused);

    let nodes = vec![
        node("sign_in", "POST", "/auth/login"),
        node("profile", "GET", "/users/me"),
    ];
    let edges: Vec<Edge<StepEdge>> = vec![Edge::new("e1", "sign_in", "profile")];

    let Ok(flow) = Flow::with_graph(nodes, edges) else {
        frame.render_widget(block, area);
        return;
    };
    let mut flow = flow.block(block);
    flow.apply_layout(Sugiyama::horizontal().with_rank_spacing(3.0));
    flow.request_fit_view_with_options(FitViewOptions {
        min_zoom: Some(1.0),
        max_zoom: Some(1.0),
        ..FitViewOptions::default()
    });
    frame.render_widget(&mut flow, area);
}

#[derive(Debug)]
struct StepNode {
    name: String,
    method: &'static str,
    path: String,
}

impl NodeContent for StepNode {
    fn render(&self, ctx: &NodeRenderContext, buf: &mut Buffer) {
        let border = if ctx.selected {
            ACTIVE_STYLE
        } else {
            INACTIVE_STYLE
        };
        let block = Block::bordered()
            .border_style(border)
            .padding(Padding::horizontal(PADDING_X));
        let inner = block.inner(ctx.area);
        block.render(ctx.area, buf);

        let [mark, body] =
            Layout::horizontal([Constraint::Length(MARK_WIDTH), Constraint::Fill(1)]).areas(inner);
        Span::styled("●", ACTIVE_STYLE).render(mark, buf);
        Text::from(vec![
            Line::from(self.name.as_str()).bold(),
            Line::from(vec![
                Span::styled(self.method, ACCENT_STYLE),
                Span::raw(" "),
                Span::styled(self.path.as_str(), INACTIVE_STYLE),
            ]),
        ])
        .render(body, buf);
    }
}

fn node(id: &str, method: &'static str, path: &str) -> Node<StepNode> {
    let body_width = id.len().max(method.len() + 1 + path.len());

    let width = body_width + 2 + 2 * PADDING_X as usize + MARK_WIDTH as usize;
    let content = StepNode {
        name: id.into(),
        method,
        path: path.into(),
    };

    Node::new(id, (0.0, 0.0), (width as f64, 4.0), content)
}
