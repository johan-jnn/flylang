/// Tracks whether you are inside or outside a "room", with rooms nested inside each other.
///
/// Each time you cross a wall, you go one level deeper, and you switch between
/// inside and outside. An odd depth means you're inside, and an even depth means you're outside.
/// Going back the way you came returns to the previous level.
///
/// The lexer uses it for string literals: `"` enters the string (inside), `&(` steps
/// out into template code (outside, but nested), and another `"` there enters a
/// new string, and so on. Leaving each one brings you back a level.
///
/// ```text
/// code  "text  &( code  "text"  )  text"  code
///  0     1       2       3   2     1    0
/// ```
#[derive(Debug, Clone)]
pub struct Room {
    depth: usize,
}

impl Room {
    /// Create a new room state, starting outside at depth 0.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_inside(&self) -> bool {
        self.depth % 2 != 0
    }
    pub fn is_outside(&self) -> bool {
        !self.is_inside()
    }

    pub fn is_strictly_inside(&self) -> bool {
        self.is_inside() && self.depth < 2
    }
    pub fn is_strictly_outside(&self) -> bool {
        self.is_outside() && self.depth < 2
    }

    pub fn is_recurcively_inside(&self) -> bool {
        self.is_inside() && !self.is_strictly_inside()
    }
    pub fn is_recurcively_outside(&self) -> bool {
        self.is_outside() && !self.is_strictly_outside()
    }

    fn enter(&mut self) {
        self.depth += 1;
    }
    fn exit(&mut self) {
        self.depth -= 1;
    }

    pub fn enter_inside(&mut self) {
        assert!(self.is_outside(), "You're already inside a room");
        self.enter();
    }
    pub fn exit_inside(&mut self) {
        assert!(self.is_inside(), "You're not inside a room");
        self.exit();
    }

    pub fn go_outside(&mut self) {
        assert!(self.is_inside(), "You're already outside");
        self.enter();
    }
    pub fn leave_outside(&mut self) {
        assert!(!self.is_inside(), "You're not outside");
        self.exit();
    }

    pub fn amount(&self) -> usize {
        self.depth % 2
    }
}

impl Default for Room {
    fn default() -> Self {
        Self { depth: 0 }
    }
}
