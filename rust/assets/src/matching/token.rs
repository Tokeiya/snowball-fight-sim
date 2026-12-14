use rand::prelude::*;
use rand_distr::{Bernoulli, Distribution};

pub struct Token {
	interval: u8,
	hit_point: f32,
	dodge_ratio: Bernoulli,
	accuracy_ratio: Bernoulli,
	attack: f32,
	tick_cnt: u8,
}

impl Token {
	pub fn new(
		interval: u8,
		hit_point: f32,
		dodge_ratio: f64,
		accuracy_ratio: f64,
		attack: f32,
	) -> Token {
		if hit_point <= 0.0 || hit_point.is_infinite() || hit_point.is_nan() {
			panic!("Invalid hit point value")
		};

		if dodge_ratio < 0.0 || dodge_ratio > 1.0 {
			panic!("Invalid dodge ratio value")
		};

		if accuracy_ratio < 0.0 || accuracy_ratio > 1.0 {
			panic!("Invalid accuracy ratio value")
		};

		if attack <= 0.0 || attack.is_infinite() || attack.is_nan() {
			panic!("Invalid attack value")
		}

		Token {
			interval,
			hit_point,
			dodge_ratio: Bernoulli::new(dodge_ratio).unwrap(),
			accuracy_ratio: Bernoulli::new(accuracy_ratio).unwrap(),
			attack,
			tick_cnt: 0,
		}
	}

	pub fn tick(&mut self) -> bool {
		self.tick_cnt += 1;

		if self.tick_cnt < self.interval {
			false
		} else {
			self.tick_cnt = 0;
			true
		}
	}

	pub fn check_attack(&self, rng: &mut impl Rng) -> bool {
		self.accuracy_ratio.sample(rng)
	}

	pub fn check_dodge(&self, rng: &mut impl Rng) -> bool {
		self.dodge_ratio.sample(rng)
	}

	pub fn set_damage(&mut self, opponent: &Token) -> bool {
		self.hit_point -= opponent.attack;

		self.hit_point > 0.0
	}

	pub fn is_alive(&self) -> bool {
		self.hit_point > 0.0
	}
}

#[cfg(test)]
pub mod test_helper {
	use super::*;
	
	impl Token {
		pub fn interval(&self) -> u8 {
			self.interval
		}

		pub fn hit_point(&self) -> f32 {
			self.hit_point
		}

		pub fn dodge_ratio(&self) -> &Bernoulli {
			&self.dodge_ratio
		}

		pub fn accuracy_ratio(&self) -> &Bernoulli {
			&self.accuracy_ratio
		}

		pub fn attack(&self) -> f32 {
			self.attack
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::panic::catch_unwind;
	#[test]
	fn try_new() {
		let fixture = Token::new(8, 50.0, 0.5, 0.6, 12.0);

		assert_eq!(fixture.interval, 8);
		assert_eq!(fixture.hit_point, 50.0);
		assert_eq!(fixture.dodge_ratio.p(), 0.5);
		assert_eq!(fixture.accuracy_ratio.p(), 0.6);
		assert_eq!(fixture.attack, 12.0);

		assert!(catch_unwind(|| Token::new(42, f32::INFINITY, 0.6, 0.4, 10.0)).is_err());
		assert!(catch_unwind(|| Token::new(42, f32::NAN, 0.6, 0.4, 10.0)).is_err());
		assert!(catch_unwind(|| Token::new(42, 0.0, 0.4, 0.6, 32.0)).is_err());

		assert!(catch_unwind(|| Token::new(42, 4.4, f64::INFINITY, 0.5, 32.0)).is_err());
		assert!(catch_unwind(|| Token::new(42, 4.4, f64::NAN, 0.5, 32.0)).is_err());
		assert!(catch_unwind(|| Token::new(42, 4.4, 1.1, 0.5, 32.0)).is_err());
		assert!(catch_unwind(|| Token::new(42, 4.4, -0.1, 0.5, 32.0)).is_err());

		assert!(catch_unwind(|| Token::new(42, 4.4, 0.5, f64::INFINITY, 32.0)).is_err());
		assert!(catch_unwind(|| Token::new(42, 4.4, 0.5, f64::NAN, 32.0)).is_err());
		assert!(catch_unwind(|| Token::new(42, 4.4, 0.5, 1.1, 32.0)).is_err());
		assert!(catch_unwind(|| Token::new(42, 4.4, 0.5, -0.1, 32.0)).is_err());

		assert!(catch_unwind(|| Token::new(42, 4.4, 0.5, 0.5, f32::INFINITY)).is_err());
		assert!(catch_unwind(|| Token::new(42, 4.4, 0.5, 0.5, f32::NAN)).is_err());
		assert!(catch_unwind(|| Token::new(42, 4.4, 0.5, 0.5, 0.0)).is_err());
	}

	#[test]
	fn check_attack() {
		let fixture = Token::new(8, 50.0, 0.5, 0.25, 12.0);
		let mut rng = rand::rng();

		let mut cnt = 0usize;

		for _ in 0..10_000 {
			if fixture.check_attack(&mut rng) {
				cnt += 1;
			}
		}

		assert!((2333..=2670).contains(&cnt))
	}

	#[test]
	fn check_dodge() {
		let fixture = Token::new(8, 50.0, 0.75, 0.25, 12.0);
		let mut rng = rand::rng();

		let mut cnt = 0usize;

		for _ in 0..10_000 {
			if fixture.check_dodge(&mut rng) {
				cnt += 1;
			}
		}

		assert!((7330..=7667).contains(&cnt))
	}

	#[test]
	fn set_damage_is_alive() {
		let mut fixture = Token::new(8, 50.0, 0.75, 0.25, 12.0);
		let opponent = Token::new(8, 50.0, 0.75, 0.25, 1.0);
		for _ in 0..49 {
			assert!(fixture.set_damage(&opponent));
			assert!(fixture.is_alive())
		}

		for _ in 0..50 {
			assert!(!fixture.set_damage(&opponent), "{}", fixture.hit_point);
			assert!(!fixture.is_alive())
		}

		fixture.hit_point = f32::NEG_INFINITY;
		assert!(!fixture.set_damage(&opponent));
		assert!(!fixture.is_alive());
	}

	#[test]
	fn tick() {
		let mut fixture = Token::new(8, 50.0, 0.75, 0.25, 12.0);
		for i in 0..0xFF_FF {
			if i & 7 == 0 {
				if i == 0 {
					continue;
				}
				assert!(fixture.tick(), "{}", i)
			} else {
				assert!(!fixture.tick())
			}
		}

		let mut fixture = Token::new(0, 50.0, 0.75, 0.25, 12.0);
		
		for _ in 0..0xff_ff {
			assert!(fixture.tick())
		}

		let mut fixture = Token::new(16, 50.0, 0.75, 0.25, 12.0);
		for i in 0..0xff_ff {
			if i & 15 == 0 {
				if i == 0 {
					continue;
				}
				assert!(fixture.tick(), "{}", i);
			} else {
				assert!(!fixture.tick());
			}
		}
	}
}
