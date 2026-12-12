use crate::character::{Outcome, Status};
pub trait Tokenizer {
	type Token<'a>: Send;
	
	fn tokenize<'a>(
		&mut self,
		status: &'a Status,
		outcome: &'a Outcome,
	) -> Self::Token<'a>;
}