use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::DefaultTerminal;
use uuid::Uuid;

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
    pub selected_scenario_id: Option<Uuid>,

    pub active_pane: ActivePane,
    pub should_quit: bool,
    pub scenarios_collapsed: bool,
}

impl App {
    pub fn new(document: Document) -> App {
        App {
            document,
            selected_scenario_id: None,

            active_pane: ActivePane::Scenarios,
            should_quit: false,
            scenarios_collapsed: false,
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
            KeyCode::Char('b') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.toggle_scenarios();
            }
            KeyCode::Up | KeyCode::Char('k') if self.active_pane == ActivePane::Scenarios => {
                self.move_selection(-1);
            }
            KeyCode::Down | KeyCode::Char('j') if self.active_pane == ActivePane::Scenarios => {
                self.move_selection(1);
            }
            _ => {}
        }
    }

    fn move_selection(&mut self, delta: isize) {
        let entries: Vec<_> = self.scenario_entries().collect();
        let current = self.selected_scenario_index();
        let next = current
            .saturating_add_signed(delta)
            .min(entries.len().saturating_sub(1));
        self.selected_scenario_id = entries[next];
    }

    pub fn scenario_entries(&self) -> impl Iterator<Item = Option<Uuid>> + '_ {
        std::iter::once(None).chain(self.document.entry_ids().map(Some))
    }

    pub fn selected_scenario_index(&self) -> usize {
        self.scenario_entries()
            .position(|entry| entry == self.selected_scenario_id)
            .unwrap_or(0)
    }

    fn focus_next(&mut self) {
        let mut next = self.active_pane.next();
        if self.scenarios_collapsed && next == ActivePane::Scenarios {
            next = next.next();
        }
        self.active_pane = next;
    }

    fn toggle_scenarios(&mut self) {
        self.scenarios_collapsed = !self.scenarios_collapsed;
        if self.scenarios_collapsed && self.active_pane == ActivePane::Scenarios {
            self.active_pane = ActivePane::Flow;
        } else if !self.scenarios_collapsed {
            self.active_pane = ActivePane::Scenarios;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(app: &mut App, key: KeyEvent) {
        app.handle_key(key);
    }

    fn ctrl_b() -> KeyEvent {
        KeyEvent::new(KeyCode::Char('b'), KeyModifiers::CONTROL)
    }

    #[test]
    fn ctrl_b_toggles_scenarios_pane() {
        let mut app = App::new(crate::loader::test_document());
        assert!(!app.scenarios_collapsed);

        press(&mut app, ctrl_b());
        assert!(app.scenarios_collapsed);

        press(&mut app, ctrl_b());
        assert!(!app.scenarios_collapsed);
    }

    #[test]
    fn plain_b_does_not_toggle() {
        let mut app = App::new(crate::loader::test_document());
        press(&mut app, KeyEvent::from(KeyCode::Char('b')));
        assert!(!app.scenarios_collapsed);
    }

    #[test]
    fn collapsing_moves_focus_off_scenarios() {
        let mut app = App::new(crate::loader::test_document());
        assert_eq!(app.active_pane, ActivePane::Scenarios);

        press(&mut app, ctrl_b());
        assert_eq!(app.active_pane, ActivePane::Flow);
    }

    #[test]
    fn collapsing_keeps_focus_on_other_panes() {
        let mut app = App::new(crate::loader::test_document());
        app.active_pane = ActivePane::Detail;

        press(&mut app, ctrl_b());
        assert_eq!(app.active_pane, ActivePane::Detail);
    }

    #[test]
    fn tab_skips_collapsed_scenarios() {
        let mut app = App::new(crate::loader::test_document());
        press(&mut app, ctrl_b()); // Flow

        press(&mut app, KeyEvent::from(KeyCode::Tab));
        assert_eq!(app.active_pane, ActivePane::Detail);

        press(&mut app, KeyEvent::from(KeyCode::Tab));
        assert_eq!(app.active_pane, ActivePane::Flow);
    }

    #[test]
    fn all_is_selected_on_start() {
        let app = App::new(crate::loader::test_document());
        assert_eq!(app.selected_scenario_id, None);
        assert_eq!(app.selected_scenario_index(), 0);
    }

    #[test]
    fn arrow_keys_move_scenario_selection_and_stop_at_edges() {
        let mut app = App::new(crate::loader::test_document());
        let project = app.document.project.id;
        let scenario = app.document.scenarios[0].id;

        press(&mut app, KeyEvent::from(KeyCode::Up));
        assert_eq!(app.selected_scenario_id, None, "stays on All");

        press(&mut app, KeyEvent::from(KeyCode::Down));
        assert_eq!(app.selected_scenario_id, Some(project));

        press(&mut app, KeyEvent::from(KeyCode::Down));
        assert_eq!(app.selected_scenario_id, Some(scenario));

        press(&mut app, KeyEvent::from(KeyCode::Char('j')));
        assert_eq!(app.selected_scenario_id, Some(scenario));

        press(&mut app, KeyEvent::from(KeyCode::Char('k')));
        assert_eq!(app.selected_scenario_id, Some(project));

        press(&mut app, KeyEvent::from(KeyCode::Char('k')));
        assert_eq!(app.selected_scenario_id, None, "back to All");
    }

    #[test]
    fn arrow_keys_do_nothing_outside_scenarios_pane() {
        let mut app = App::new(crate::loader::test_document());
        app.active_pane = ActivePane::Flow;
        press(&mut app, KeyEvent::from(KeyCode::Down));
        assert_eq!(app.selected_scenario_id, None);
    }

    #[test]
    fn tab_cycles_all_panes_when_open() {
        let mut app = App::new(crate::loader::test_document());
        for expected in [ActivePane::Flow, ActivePane::Detail, ActivePane::Scenarios] {
            press(&mut app, KeyEvent::from(KeyCode::Tab));
            assert_eq!(app.active_pane, expected);
        }
    }
}
