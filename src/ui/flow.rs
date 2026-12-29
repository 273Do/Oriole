use rataflow::{FitViewOptions, Flow, Sugiyama};
use ratatui::{Frame, layout::Rect};

use super::pane_block;

const DEMO_EDGES: &[(&str, &str)] = &[
    ("sign_in", "profile"),
    ("profile", "recent_posts"),
    ("profile", "unread_notifications"),
    ("profile", "stats"),
];

pub fn render(frame: &mut Frame, area: Rect, focused: bool) {
    let block = pane_block("Flow", focused);

    let Ok(flow) = Flow::from_edges(
        DEMO_EDGES,
        Sugiyama::horizontal()
            .with_auto_size()
            .with_node_spacing(1.0)
            .with_rank_spacing(3.0),
    ) else {
        frame.render_widget(block, area);
        return;
    };
    let mut flow = flow.block(block);
    // 縮小すると文字が潰れるので、等倍のまま中央に置く
    flow.request_fit_view_with_options(FitViewOptions {
        min_zoom: Some(1.0),
        max_zoom: Some(1.0),
        ..FitViewOptions::default()
    });
    frame.render_widget(&mut flow, area);
}
