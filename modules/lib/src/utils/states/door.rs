/// A 'door' is a simple state than can be defined by you as if you're "inside" or "outside" some state.
/// For exemple, it can be used to know if you're in a string or not, recurcively (like a string than is not inside a string that is in a string)
#[derive(Debug, Clone)]
pub struct Door {
    state: usize,
}

impl Door {
    /// Create a new door and place you outside the state
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_inside(&self) -> bool {
        self.state % 2 != 0
    }
    pub fn is_outside(&self) -> bool {
        !self.is_inside()
    }

    pub fn is_strictly_inside(&self) -> bool {
        self.state == 1
    }
    pub fn is_strictly_outside(&self) -> bool {
        self.state == 0
    }

    pub fn is_recurcively_inside(&self) -> bool {
        self.is_inside() && !self.is_strictly_inside()
    }
    pub fn is_recurcively_outside(&self) -> bool {
        self.is_outside() && !self.is_strictly_outside()
    }

    fn go_deeper(&mut self) {
        self.state += 1;
    }
    fn quit_deeper(&mut self) {
        self.state -= 1;
    }

    pub fn go_inside(&mut self) {
        assert!(self.is_outside(), "You're already inside");
        self.go_deeper();
    }
    pub fn quit_inside(&mut self) {
        assert!(self.is_inside(), "You're already outside");
        self.quit_deeper();
    }

    pub fn go_outside(&mut self) {
        assert!(self.is_inside(), "You're already outside");
        self.go_deeper();
    }
    pub fn quit_outside(&mut self) {
        assert!(!self.is_inside(), "You're already outside");
        self.quit_deeper();
    }

    pub fn deep(&self) -> usize {
        self.state % 2
    }
}

impl Default for Door {
    fn default() -> Self {
        Self { state: 0 }
    }
}
