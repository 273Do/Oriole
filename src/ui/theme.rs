use ratatui::style::{Color, Modifier, Style};

use crate::loader::Method;

pub const MAIN_COLOR: Color = Color::Rgb(253, 145, 1);

pub const ACTIVE_STYLE: Style = Style::new().fg(MAIN_COLOR);
pub const ACCENT_STYLE: Style = Style::new().fg(MAIN_COLOR).add_modifier(Modifier::BOLD);
pub const INACTIVE_STYLE: Style = Style::new().add_modifier(Modifier::DIM);

pub const GET_COLOR: Color = Color::Rgb(86, 194, 207);
pub const HEAD_COLOR: Color = Color::Rgb(79, 154, 163);
pub const OPTIONS_COLOR: Color = Color::Rgb(140, 140, 140);
pub const POST_COLOR: Color = Color::Rgb(217, 184, 74);
pub const PUT_COLOR: Color = Color::Rgb(154, 127, 214);
pub const PATCH_COLOR: Color = Color::Rgb(187, 166, 238);
pub const DELETE_COLOR: Color = Color::Rgb(217, 102, 159);

pub const SUCCESS_COLOR: Color = Color::Rgb(140, 200, 90);
pub const FAILURE_COLOR: Color = Color::Rgb(229, 83, 61);
pub const RUNNING_COLOR: Color = Color::Rgb(232, 139, 60);
pub const PENDING_COLOR: Color = Color::Rgb(140, 140, 140);
pub const SELECTED_COLOR: Color = Color::Rgb(79, 142, 240);

pub const fn method_style(method: Method) -> Style {
    let color = match method {
        Method::Get => GET_COLOR,
        Method::Head => HEAD_COLOR,
        Method::Options => OPTIONS_COLOR,
        Method::Post => POST_COLOR,
        Method::Put => PUT_COLOR,
        Method::Patch => PATCH_COLOR,
        Method::Delete => DELETE_COLOR,
    };
    Style::new().fg(color)
}
