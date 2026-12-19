use crate::interfaces::errors::raisable::LangRaisable;

pub type LangResult<'script, Ok> = Result<Ok, dyn LangRaisable<'script>>;
