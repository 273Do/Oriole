use ratatui::style::{Color, Modifier, Style};

use crate::loader::Method;

pub const MAIN_COLOR: Color = Color::Rgb(253, 145, 1);

pub const ACTIVE_STYLE: Style = Style::new().fg(MAIN_COLOR);
pub const ACCENT_STYLE: Style = Style::new().fg(MAIN_COLOR).add_modifier(Modifier::BOLD);
pub const INACTIVE_STYLE: Style = Style::new().add_modifier(Modifier::DIM);

pub const GET_COLOR: Color = Color::Rgb(0x56, 0xC2, 0xCF);
pub const HEAD_COLOR: Color = Color::Rgb(0x4F, 0x9A, 0xA3);
pub const OPTIONS_COLOR: Color = Color::Rgb(0x8C, 0x8C, 0x8C);
pub const POST_COLOR: Color = Color::Rgb(0xD9, 0xB8, 0x4A);
pub const PUT_COLOR: Color = Color::Rgb(0x9A, 0x7F, 0xD6);
pub const PATCH_COLOR: Color = Color::Rgb(0xBB, 0xA6, 0xEE);
pub const DELETE_COLOR: Color = Color::Rgb(0xD9, 0x66, 0x9F);

pub const SUCCESS_COLOR: Color = Color::Rgb(0x8C, 0xC8, 0x5A);
pub const FAILURE_COLOR: Color = Color::Rgb(0xE5, 0x53, 0x3D);
pub const RUNNING_COLOR: Color = Color::Rgb(0xE8, 0x8B, 0x3C);
pub const PENDING_COLOR: Color = Color::Rgb(0x8C, 0x8C, 0x8C);
pub const SELECTED_COLOR: Color = Color::Rgb(0x4F, 0x8E, 0xF0);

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
