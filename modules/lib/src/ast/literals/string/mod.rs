use crate::ast::{literals::string::part::StringPart, modules::localizable::ModuleLocation};

pub mod part;

pub struct String {
    pub parts: Vec<StringPart>,
    pub loc: ModuleLocation,
}
