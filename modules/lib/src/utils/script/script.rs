use std::{
    fmt::Debug,
    ops::{
        Bound::{Excluded, Included},
        RangeBounds,
    },
};

use crate::utils::script::{slice::LangScriptSlice, vendors::LangScriptVendor};

pub trait LangScript: Debug {
    fn chars(&self) -> &Vec<char>;
    fn vendor(&self) -> LangScriptVendor<'_>;

    fn content(&self) -> String {
        self.chars().iter().collect()
    }

    fn slice<'me, R: RangeBounds<usize>>(&'me self, range: R) -> LangScriptSlice<'me>
    where
        Self: Sized,
    {
        let start: usize = match range.start_bound() {
            Included(i) => i.clone(),
            Excluded(i) => i.clone() + 1,
            _ => 0,
        };

        let end: usize = match range.start_bound() {
            Included(i) => i.clone(),
            Excluded(i) => i.clone() - 1,
            _ => self.content().len(),
        };

        LangScriptSlice {
            script: self,
            slice: [start, end],
        }
    }
}
