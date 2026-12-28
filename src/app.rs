mod scenarios;

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::DefaultTerminal;

pub use self::scenarios::ScenariosPane;
use crate::{loader::Document, ui};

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

#[derive(Debug)]
pub struct App {
    pub document: Document,
    pub scenarios: ScenariosPane,

    pub active_pane: ActivePane,
    pub should_quit: bool,
}

impl App {
    pub fn new(document: Document) -> App {
        App {
            document,
            scenarios: ScenariosPane::default(),

            active_pane: ActivePane::Scenarios,
            should_quit: false,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        while !self.should_quit {
            terminal.draw(|frame| ui::render(frame, self))?;
            if let Some(key) = crossterm::event::read()?.as_key_press_event() {
                self.handle_key(key);
            }
        }
        Ok(())
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => self.should_quit = true,
            KeyCode::Tab => self.focus_next(),
            _ => match self.active_pane {
                ActivePane::Scenarios => self.scenarios.handle_key(key, &self.document),
                ActivePane::Flow | ActivePane::Detail => {}
            },
        }
    }

    fn focus_next(&mut self) {
        self.active_pane = self.active_pane.next();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(app: &mut App, key: KeyEvent) {
        app.handle_key(key);
    }

    #[test]
    fn keys_go_to_scenarios_pane_when_focused() {
        let mut app = App::new(crate::loader::test_document());
        press(&mut app, KeyEvent::from(KeyCode::Down));
        assert_eq!(app.scenarios.selected_id, Some(app.document.project.id));
    }

    #[test]
    fn keys_do_not_reach_scenarios_pane_when_unfocused() {
        let mut app = App::new(crate::loader::test_document());
        app.active_pane = ActivePane::Flow;
        press(&mut app, KeyEvent::from(KeyCode::Down));
        assert_eq!(app.scenarios.selected_id, None);
    }

    #[test]
    fn tab_cycles_all_panes() {
        let mut app = App::new(crate::loader::test_document());
        for expected in [ActivePane::Flow, ActivePane::Detail, ActivePane::Scenarios] {
            press(&mut app, KeyEvent::from(KeyCode::Tab));
            assert_eq!(app.active_pane, expected);
        }
    }
}
