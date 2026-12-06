#[derive(Debug)]
pub enum ScriptError {
    InvalidSlice([usize; 2], usize),
    FileNotRead(),
}
