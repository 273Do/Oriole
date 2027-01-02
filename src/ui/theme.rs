use ratatui::style::{Color, Modifier, Style};

pub const MAIN_COLOR: Color = Color::Rgb(253, 145, 1);

pub const ACTIVE_STYLE: Style = Style::new().fg(MAIN_COLOR);
pub const ACCENT_STYLE: Style = Style::new().fg(MAIN_COLOR).add_modifier(Modifier::BOLD);
pub const INACTIVE_STYLE: Style = Style::new().add_modifier(Modifier::DIM);
