use crate::character::{Outcome, Status};

pub struct Tokenizer;

const ACCURACY: [f64; 8] = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8];
const DODGE: [f64; 8] = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8];
const INTERVAL: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];
const HP: [f32; 8] = [10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0];
const ATTACK: [f32; 8] = [5.0, 10.0, 15.0, 20.0, 25.0, 30.0, 35.0, 40.0];
impl super::matching::Tokenizer for Tokenizer {
	type Token<'a> = super::matching::Token<'a>;

	fn tokenize<'a>(&mut self, status: &Status, outcome: &'a Outcome) -> Self::Token<'a> {
		Self::Token::new(
			outcome,
			INTERVAL[status.agility() as usize],
			HP[status.bulk() as usize],
			DODGE[status.dodge() as usize],
			ACCURACY[status.accuracy() as usize],
			ATTACK[status.muscular() as usize],
		)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::matching::Tokenizer as _;
	use std::ptr::eq;
	
	#[test]
	fn tokenize() {
		let mut fixture = Tokenizer;

		// Accuracy
		for i in 0u8..8 {
			let outcome = Outcome::default();
			let status = Status::new(i, 1, 2, 3, 4);

			let token = fixture.tokenize(&status, &outcome);

			assert!(eq(token.outcome(), &outcome));
			assert_eq!(token.accuracy_ratio().p(), ACCURACY[i as usize]);
			assert_eq!(token.dodge_ratio().p(), DODGE[2]);
			assert_eq!(token.interval(), INTERVAL[1]);
			assert_eq!(token.hit_point(), HP[4]);
			assert_eq!(token.attack(), ATTACK[3]);
		}

		// Agility
		for i in 0u8..8 {
			let outcome = Outcome::default();
			let status = Status::new(0, i, 2, 3, 4);

			let token = fixture.tokenize(&status, &outcome);

			assert!(eq(token.outcome(), &outcome));
			assert_eq!(token.accuracy_ratio().p(), ACCURACY[0]);
			assert_eq!(token.dodge_ratio().p(), DODGE[2]);
			assert_eq!(token.interval(), INTERVAL[i as usize]);
			assert_eq!(token.hit_point(), HP[4]);
			assert_eq!(token.attack(), ATTACK[3]);
		}

		// Dodge
		for i in 0u8..8 {
			let outcome = Outcome::default();
			let status = Status::new(0, 1, i, 3, 4);

			let token = fixture.tokenize(&status, &outcome);

			assert!(eq(token.outcome(), &outcome));
			assert_eq!(token.accuracy_ratio().p(), ACCURACY[0]);
			assert_eq!(token.dodge_ratio().p(), DODGE[i as usize]);
			assert_eq!(token.interval(), INTERVAL[1]);
			assert_eq!(token.hit_point(), HP[4]);
			assert_eq!(token.attack(), ATTACK[3]);
		}

		// Muscular
		for i in 0u8..8 {
			let outcome = Outcome::default();
			let status = Status::new(0, 1, 2, i, 4);

			let token = fixture.tokenize(&status, &outcome);

			assert!(eq(token.outcome(), &outcome));
			assert_eq!(token.accuracy_ratio().p(), ACCURACY[0]);
			assert_eq!(token.dodge_ratio().p(), DODGE[2]);
			assert_eq!(token.interval(), INTERVAL[1]);
			assert_eq!(token.hit_point(), HP[4]);
			assert_eq!(token.attack(), ATTACK[i as usize]);
		}

		// Bulk
		for i in 0u8..8 {
			let outcome = Outcome::default();
			let status = Status::new(0, 1, 2, 3, i);

			let token = fixture.tokenize(&status, &outcome);

			assert!(eq(token.outcome(), &outcome));
			assert_eq!(token.accuracy_ratio().p(), ACCURACY[0]);
			assert_eq!(token.dodge_ratio().p(), DODGE[2]);
			assert_eq!(token.interval(), INTERVAL[1]);
			assert_eq!(token.hit_point(), HP[i as usize]);
			assert_eq!(token.attack(), ATTACK[3]);
		}
	}
}
