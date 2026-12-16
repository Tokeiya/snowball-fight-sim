use crate::character::Character;
use crate::matching::Tokenizer;
use rand::Rng;
use crate::field::field::Winner;

pub struct Field;

impl super::field::Field for Field {
	fn battle(
		&self,
		rng: &mut impl Rng,
		left: &Character,
		right: &Character,
		tokenizer: &mut impl Tokenizer,
	)->Winner {
		let mut l = tokenizer.tokenize(left.status());
		let mut r = tokenizer.tokenize(right.status());

		loop {
			if l.tick() {
				if l.check_attack(rng) && !r.check_dodge(rng) {
					r.set_damage(&l);
				}
			}

			if r.tick() {
				if r.check_attack(rng) && !l.check_dodge(rng) {
					l.set_damage(&r);
				}
			}

			match (l.is_alive(), r.is_alive()) {
				(true, true) => continue,
				(true, false) => {
					left.outcome().increment_wins();
					right.outcome().increment_losses();
					return Winner::Left;
				}
				(false, true) => {
					left.outcome().increment_losses();
					right.outcome().increment_wins();
					return Winner::Right;
				}
				(false, false) => {
					left.outcome().increment_draws();
					right.outcome().increment_draws();
					return Winner::Draw;
				}
			}
		}
	}
}
