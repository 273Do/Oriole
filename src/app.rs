use ratatui::DefaultTerminal;

use crate::ui;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ActivePane {
    #[default]
    Scenarios,
    Flow,
    Detail,
}

#[derive(Debug, Default)]
pub struct App {
    pub active_pane: ActivePane,
}

impl App {
    pub fn new() -> App {
        App {
            active_pane: ActivePane::Scenarios,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        loop {
            terminal.draw(ui::render)?;
            if crossterm::event::read()?.is_key_press() {
                break Ok(());
            }
        }
    }
}
