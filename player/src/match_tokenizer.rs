use super::character_outcome::Outcome;
use super::character_status::Status;

pub trait Tokenizer {
    type Token: Send;
    fn tokenize(&mut self, status: &Status, outcome: &Outcome) -> Self::Token;
}
