use crate::flylang::ast::{literals::string::part::StringPart, utils::localizable::ModuleLocation};

pub mod part;

pub struct String {
    pub parts: Vec<StringPart>,
    pub loc: ModuleLocation,
}
