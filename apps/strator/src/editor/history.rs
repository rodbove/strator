use std::mem;

use strator_project::Scene2d;

const LIMIT: usize = 200;

pub struct History {
    undo: Vec<Scene2d>,
    redo: Vec<Scene2d>,
    baseline: Scene2d,
}

impl History {
    pub fn new(scene: Scene2d) -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            baseline: scene,
        }
    }

    pub fn commit(&mut self, scene: &Scene2d) {
        if *scene == self.baseline {
            return;
        }
        self.undo
            .push(mem::replace(&mut self.baseline, scene.clone()));
        if self.undo.len() > LIMIT {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub fn undo(&mut self, scene: &mut Scene2d) {
        self.commit(scene);
        if let Some(previous) = self.undo.pop() {
            self.redo
                .push(mem::replace(&mut self.baseline, previous.clone()));
            *scene = previous;
        }
    }

    pub fn redo(&mut self, scene: &mut Scene2d) {
        self.commit(scene);
        if let Some(next) = self.redo.pop() {
            self.undo
                .push(mem::replace(&mut self.baseline, next.clone()));
            *scene = next;
        }
    }

    pub fn can_undo(&self, scene: &Scene2d) -> bool {
        !self.undo.is_empty() || *scene != self.baseline
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(gravity: f32) -> Scene2d {
        Scene2d {
            gravity,
            ..Scene2d::default()
        }
    }

    #[test]
    fn undoes_and_redoes_commits() {
        let mut history = History::new(scene(1.0));
        let mut current = scene(2.0);
        history.commit(&current);
        current = scene(3.0);
        history.commit(&current);
        history.undo(&mut current);
        assert_eq!(current.gravity, 2.0);
        history.undo(&mut current);
        assert_eq!(current.gravity, 1.0);
        history.redo(&mut current);
        assert_eq!(current.gravity, 2.0);
    }

    #[test]
    fn undo_commits_pending_changes_first() {
        let mut history = History::new(scene(1.0));
        let mut current = scene(5.0);
        history.undo(&mut current);
        assert_eq!(current.gravity, 1.0);
        history.redo(&mut current);
        assert_eq!(current.gravity, 5.0);
    }

    #[test]
    fn new_commit_clears_redo() {
        let mut history = History::new(scene(1.0));
        let mut current = scene(2.0);
        history.commit(&current);
        history.undo(&mut current);
        current = scene(9.0);
        history.commit(&current);
        assert!(!history.can_redo());
    }
}
