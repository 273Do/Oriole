use crossterm::event::{KeyCode, KeyEvent};
use uuid::Uuid;

use crate::loader::Document;

#[derive(Debug, Default)]
pub struct ScenariosPane {
    pub selected_id: Option<Uuid>,
}

impl ScenariosPane {
    pub fn handle_key(&mut self, key: KeyEvent, doc: &Document) {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(doc, -1),
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(doc, 1),
            _ => {}
        }
    }

    pub fn entries(doc: &Document) -> impl Iterator<Item = Option<Uuid>> + '_ {
        std::iter::once(None).chain(doc.entry_ids().map(Some))
    }

    pub fn selected_index(&self, doc: &Document) -> usize {
        Self::entries(doc)
            .position(|entry| entry == self.selected_id)
            .unwrap_or(0)
    }

    fn move_selection(&mut self, doc: &Document, delta: isize) {
        let entries: Vec<_> = Self::entries(doc).collect();
        let next = self
            .selected_index(doc)
            .saturating_add_signed(delta)
            .min(entries.len().saturating_sub(1));
        self.selected_id = entries[next];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_is_selected_by_default() {
        let doc = crate::loader::test_document();
        let pane = ScenariosPane::default();
        assert_eq!(pane.selected_id, None);
        assert_eq!(pane.selected_index(&doc), 0);
    }

    #[test]
    fn arrow_keys_move_selection_and_stop_at_edges() {
        let doc = crate::loader::test_document();
        let mut pane = ScenariosPane::default();
        let project = doc.project.id;
        let scenario = doc.scenarios[0].id;
        let mut press = |code| {
            pane.handle_key(KeyEvent::from(code), &doc);
            pane.selected_id
        };

        assert_eq!(press(KeyCode::Up), None, "stays on All");
        assert_eq!(press(KeyCode::Down), Some(project));
        assert_eq!(press(KeyCode::Down), Some(scenario));
        assert_eq!(press(KeyCode::Char('j')), Some(scenario), "stays on last");
        assert_eq!(press(KeyCode::Char('k')), Some(project));
        assert_eq!(press(KeyCode::Char('k')), None, "back to All");
    }
}
