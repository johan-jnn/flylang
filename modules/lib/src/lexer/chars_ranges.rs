use std::ops::{RangeBounds, RangeInclusive};

type CharRangeDef = &'static [RangeInclusive<u32>];

pub static DIGITS: CharRangeDef = &[0x30..=0x39];

pub static WORD_BASE: CharRangeDef = &[0x41..=0x5a, 0x5f..=0x5f, 0x61..=0x7a, 0xc380..=0xcaaf];
pub static WORD_NOT_FIRST: CharRangeDef = &[0x30..=0x39];

pub fn is_in_range(c: &char, r: &[impl RangeBounds<u32>]) -> bool {
    let code = u32::from(c.clone());
    r.iter().any(|r| r.contains(&code))
}
