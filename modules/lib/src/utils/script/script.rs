use std::fmt::Debug;

pub trait LangScript: Debug {
    fn src(&self) -> String;
}
