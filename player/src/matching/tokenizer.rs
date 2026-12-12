use crate::character::{Outcome,Status};
pub trait Tokenizer {
    type Token: Send;
    fn tokenize(&mut self, status: &Status, outcome: &Outcome) -> Self::Token;
}
