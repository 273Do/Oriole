use crossterm::event::{KeyCode, KeyEvent};
use ratatui::DefaultTerminal;

use crate::ui;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ActivePane {
    #[default]
    Scenarios,
    Flow,
    Detail,
}

impl ActivePane {
    pub fn next(self) -> Self {
        match self {
            Self::Scenarios => Self::Flow,
            Self::Flow => Self::Detail,
            Self::Detail => Self::Scenarios,
        }
    }
}

#[derive(Debug, Default)]
pub struct App {
    pub active_pane: ActivePane,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> App {
        App {
            active_pane: ActivePane::Scenarios,
            should_quit: false,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        loop {
            terminal.draw(|frame| ui::render(frame, self))?;
            if crossterm::event::read()?.is_key_press() {
                break Ok(());
            }
        }
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Tab => self.active_pane = self.active_pane.next(),
            _ => {}
        }
    }
}
