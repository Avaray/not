#[derive(Debug, Clone)]
pub struct UndoStack<T: Clone> {
    past: Vec<T>,
    future: Vec<T>,
    cap: usize,
}

impl<T: Clone> UndoStack<T> {
    pub fn new(cap: usize) -> Self {
        Self { past: Vec::new(), future: Vec::new(), cap: cap.max(1) }
    }

    pub fn push(&mut self, state: T) {
        if self.past.len() >= self.cap {
            self.past.remove(0);
        }
        self.past.push(state);
        self.future.clear();
    }

    pub fn undo(&mut self, current: T) -> Option<T> {
        let previous = self.past.pop()?;
        self.future.push(current);
        Some(previous)
    }

    pub fn redo(&mut self, current: T) -> Option<T> {
        let next = self.future.pop()?;
        self.past.push(current);
        Some(next)
    }

    pub fn clear(&mut self) {
        self.past.clear();
        self.future.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_redo_round_trip() {
        let mut stack = UndoStack::new(10);
        stack.push("a");
        stack.push("b");
        assert_eq!(stack.undo("c"), Some("b"));
        assert_eq!(stack.undo("b"), Some("a"));
        assert_eq!(stack.undo("a"), None);
        assert_eq!(stack.redo("a"), Some("b"));
        assert_eq!(stack.redo("b"), Some("c"));
        assert_eq!(stack.redo("c"), None);
    }

    #[test]
    fn push_clears_redo_and_caps_history() {
        let mut stack = UndoStack::new(2);
        stack.push(1);
        stack.push(2);
        stack.push(3);
        assert_eq!(stack.undo(4), Some(3));
        assert_eq!(stack.undo(3), Some(2));
        assert_eq!(stack.undo(2), None);
    }
}
