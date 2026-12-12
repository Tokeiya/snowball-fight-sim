use crate::character::Status;
pub trait Tokenizer {
	fn tokenize(&self, status: &Status) -> super::Token;
}
