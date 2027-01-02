use rataflow::{
    Edge, FitViewOptions, Flow, Node, NodeContent, NodeRenderContext, StepEdge, Sugiyama,
};
use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, Padding, Widget},
};

use super::{
    pane_block,
    theme::{
        FAILURE_COLOR, INACTIVE_STYLE, PENDING_COLOR, RUNNING_COLOR, SELECTED_COLOR, SUCCESS_COLOR,
        method_style,
    },
};
use crate::loader::Method;

const PADDING_X: u16 = 1;
const MARK_WIDTH: u16 = 2;

pub fn render(frame: &mut Frame, area: Rect, focused: bool) {
    let block = pane_block("Flow", focused);

    // TODO: デモ用の固定データ。Document と実行結果から作るようにする
    let nodes = vec![
        node("sign_in", Method::Post, "/auth/login", Status::Success),
        node("profile", Method::Get, "/users/me", Status::Running),
        node("update_name", Method::Patch, "/users/me", Status::Pending),
        node("delete_post", Method::Delete, "/posts/1", Status::Failure),
    ];
    let edges: Vec<Edge<StepEdge>> = vec![
        Edge::new("e1", "sign_in", "profile"),
        Edge::new("e2", "profile", "update_name"),
        Edge::new("e3", "profile", "delete_post"),
    ];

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

#[derive(Debug, Clone, Copy)]
enum Status {
    Success,
    Failure,
    Running,
    Pending,
}

impl Status {
    const fn mark(self) -> &'static str {
        match self {
            Self::Success => "✓",
            Self::Failure => "✗",
            Self::Running => "◐",
            Self::Pending => "◌",
        }
    }

    const fn style(self) -> Style {
        let color = match self {
            Self::Success => SUCCESS_COLOR,
            Self::Failure => FAILURE_COLOR,
            Self::Running => RUNNING_COLOR,
            Self::Pending => PENDING_COLOR,
        };
        Style::new().fg(color)
    }
}

#[derive(Debug)]
struct StepNode {
    name: String,
    method: Method,
    path: String,
    status: Status,
}

impl NodeContent for StepNode {
    fn render(&self, ctx: &NodeRenderContext, buf: &mut Buffer) {
        let border = if ctx.selected {
            Style::new().fg(SELECTED_COLOR)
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
        Span::styled(self.status.mark(), self.status.style()).render(mark, buf);
        let text = Text::from(vec![
            Line::from(self.name.as_str()).bold(),
            Line::from(vec![
                Span::styled(self.method.as_str(), method_style(self.method)),
                Span::raw(" "),
                Span::styled(self.path.as_str(), INACTIVE_STYLE),
            ]),
        ]);

        match self.status {
            Status::Pending => text.patch_style(INACTIVE_STYLE),
            _ => text,
        }
        .render(body, buf);
    }
}

fn node(id: &str, method: Method, path: &str, status: Status) -> Node<StepNode> {
    let body_width = id.len().max(method.as_str().len() + 1 + path.len());

    let width = body_width + 2 + 2 * PADDING_X as usize + MARK_WIDTH as usize;
    let content = StepNode {
        name: id.into(),
        method,
        path: path.into(),
        status,
    };

    Node::new(id, (0.0, 0.0), (width as f64, 4.0), content)
}
