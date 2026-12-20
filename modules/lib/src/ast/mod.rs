use crate::ast::statements::Statement;

#[cfg(feature = "ast")]
pub mod modules;

#[cfg(feature = "ast")]
pub mod definables;
pub mod errors;
#[cfg(feature = "ast")]
pub mod expressions;
#[cfg(feature = "ast")]
pub mod interfaces;
#[cfg(feature = "ast")]
pub mod literals;
#[cfg(feature = "ast")]
pub mod operations;
#[cfg(feature = "ast")]
pub mod statements;

#[cfg(feature = "ast")]
pub type EntrypointNode = Statement;
