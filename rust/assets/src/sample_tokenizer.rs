use crate::character::Status;
use crate::matching::Token;

pub struct Tokenizer;

const ACCURACY: [f64; 8] = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8];
const DODGE: [f64; 8] = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8];
const INTERVAL: [u8; 8] = [8, 7, 6, 5, 4, 3, 2, 1];
const HP: [f32; 8] = [10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0];
const ATTACK: [f32; 8] = [5.0, 10.0, 15.0, 20.0, 25.0, 30.0, 35.0, 40.0];
impl super::matching::Tokenizer for Tokenizer {
	fn tokenize(&self, status: &Status) -> super::matching::Token {
		Token::new(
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

	#[test]
	fn tokenize() {
		let fixture = Tokenizer;

		// Accuracy
		for i in 0u8..8 {
			let agi=7-i;
			let status = Status::new(i, agi, 6, 7,5);
			let token = fixture.tokenize(&status);

			assert_eq!(token.accuracy_ratio().p(), ACCURACY[i as usize]);
			assert_eq!(token.dodge_ratio().p(), DODGE[6]);
			assert_eq!(token.interval(), INTERVAL[agi as usize]);
			assert_eq!(token.hit_point(), HP[5]);
			assert_eq!(token.attack(), ATTACK[7]);
		}

		// Agility
		for i in 0u8..8 {
			let acq=7-i;
			let status = Status::new(acq, i, 6, 7, 5);
			let token = fixture.tokenize(&status);

			assert_eq!(token.accuracy_ratio().p(), ACCURACY[acq as usize]);
			assert_eq!(token.dodge_ratio().p(), DODGE[6]);
			assert_eq!(token.interval(), INTERVAL[i as usize]);
			assert_eq!(token.hit_point(), HP[5]);
			assert_eq!(token.attack(), ATTACK[7]);
		}

		// Dodge
		for i in 0u8..8 {
			let acq=7-i;
			let status = Status::new(acq, 5, i, 6, 7);
			let token = fixture.tokenize(&status);

			assert_eq!(token.accuracy_ratio().p(), ACCURACY[acq as usize]);
			assert_eq!(token.dodge_ratio().p(), DODGE[i as usize]);
			assert_eq!(token.interval(), INTERVAL[5]);
			assert_eq!(token.hit_point(), HP[7]);
			assert_eq!(token.attack(), ATTACK[6]);
		}

		// Muscular
		for i in 0u8..8 {
			let acq=7-i;
			let status = Status::new(acq, 5, 6, i, 7);

			let token = fixture.tokenize(&status);

			assert_eq!(token.accuracy_ratio().p(), ACCURACY[acq as usize]);
			assert_eq!(token.dodge_ratio().p(), DODGE[6]);
			assert_eq!(token.interval(), INTERVAL[5]);
			assert_eq!(token.hit_point(), HP[7]);
			assert_eq!(token.attack(), ATTACK[i as usize]);
		}

		// Bulk
		for i in 0u8..8 {
			let acq=7-i;
			let status = Status::new(acq, 5, 6, 7, i);

			let token = fixture.tokenize(&status);

			assert_eq!(token.accuracy_ratio().p(), ACCURACY[acq as usize]);
			assert_eq!(token.dodge_ratio().p(), DODGE[6]);
			assert_eq!(token.interval(), INTERVAL[5]);
			assert_eq!(token.hit_point(), HP[i as usize]);
			assert_eq!(token.attack(), ATTACK[7]);
		}
	}
}
