#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockType {
    Priority,
    Loop,
    Function,
    Object,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    Block(BlockType),
    Module,
    String,
}
