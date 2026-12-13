use crate::character::*;
use crate::matching::*;
use rand::prelude::*;
pub trait Field {
	fn battle(
		&self,
		rng: &mut impl Rng,
		left: &Character,
		right: &Character,
		tokenizer: &mut impl Tokenizer,
	);
}
