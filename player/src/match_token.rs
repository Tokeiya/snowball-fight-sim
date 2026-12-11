use super::character_outcome::Outcome;
use rand::prelude::*;
use rand_distr::num_traits::float::FloatCore;
use rand_distr::{Bernoulli, Distribution};

pub struct Token<'a> {
    id: u32,
    outcome: &'a Outcome,
    interval: u8,
    hit_point: f32,
    dodge_ratio: Bernoulli,
    accuracy_ratio: Bernoulli,
    attack: f32,
}

impl Token<'_> {
    pub fn new(
        id: u32,
        outcome: &Outcome,
        interval: u8,
        hit_point: f32,
        dodge_ratio: f64,
        accuracy_ratio: f64,
        attack: f32,
    ) -> Token<'_> {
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
            id,
            outcome,
            interval,
            hit_point,
            dodge_ratio: Bernoulli::new(dodge_ratio).unwrap(),
            accuracy_ratio: Bernoulli::new(accuracy_ratio).unwrap(),
            attack,
        }
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn check_attack(&self, rng: &mut impl Rng) -> bool {
        self.accuracy_ratio.sample(rng)
    }

    pub fn check_dodge(&self, rng: &mut impl Rng) -> bool {
        self.dodge_ratio.sample(rng)
    }

    pub fn set_damage(&mut self, value: f32) -> bool {
        if value < 0.0 || !value.is_finite() {
            panic!("Invalid damage value");
        }

        self.hit_point -= value;
        self.hit_point <= 0.0
    }
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::panic::{AssertUnwindSafe, catch_unwind};
	use std::ptr::eq;
	#[test]
	fn try_new() {
        let outcome = Outcome::default();
        let fixture = Token::new(42, &outcome, 8, 50.0, 0.5, 0.6, 12.0);
        assert_eq!(fixture.id, 42);
        assert!(eq(fixture.outcome, &outcome));

        assert_eq!(fixture.interval, 8);
        assert_eq!(fixture.hit_point, 50.0);
        assert_eq!(fixture.dodge_ratio.p(), 0.5);
        assert_eq!(fixture.accuracy_ratio.p(), 0.6);
        assert_eq!(fixture.attack, 12.0);

        assert!(
            catch_unwind(|| Token::new(42, &outcome, 42, f32::INFINITY, 0.6, 0.4, 10.0)).is_err()
        );
        assert!(catch_unwind(|| Token::new(42, &outcome, 42, f32::NAN, 0.6, 0.4, 10.0)).is_err());
        assert!(catch_unwind(|| Token::new(42, &outcome, 42, 0.0, 0.4, 0.6, 32.0)).is_err());

        assert!(
            catch_unwind(|| Token::new(42, &outcome, 42, 4.4, f64::INFINITY, 0.5, 32.0)).is_err()
        );
        assert!(catch_unwind(|| Token::new(42, &outcome, 42, 4.4, f64::NAN, 0.5, 32.0)).is_err());
        assert!(catch_unwind(|| Token::new(42, &outcome, 42, 4.4, 1.1, 0.5, 32.0)).is_err());
        assert!(catch_unwind(|| Token::new(42, &outcome, 42, 4.4, -0.1, 0.5, 32.0)).is_err());

        assert!(
            catch_unwind(|| Token::new(42, &outcome, 42, 4.4, 0.5, f64::INFINITY, 32.0)).is_err()
        );
        assert!(catch_unwind(|| Token::new(42, &outcome, 42, 4.4, 0.5, f64::NAN, 32.0)).is_err());
        assert!(catch_unwind(|| Token::new(42, &outcome, 42, 4.4, 0.5, 1.1, 32.0)).is_err());
        assert!(catch_unwind(|| Token::new(42, &outcome, 42, 4.4, 0.5, -0.1, 32.0)).is_err());

        assert!(
            catch_unwind(|| Token::new(42, &outcome, 42, 4.4, 0.5, 0.5, f32::INFINITY)).is_err()
        );
        assert!(catch_unwind(|| Token::new(42, &outcome, 42, 4.4, 0.5, 0.5, f32::NAN)).is_err());
        assert!(catch_unwind(|| Token::new(42, &outcome, 42, 4.4, 0.5, 0.5, 0.0)).is_err());
    }

    #[test]
    fn id() {
        let outcome = Outcome::default();
        let fixture = Token::new(42, &outcome, 8, 50.0, 0.5, 0.6, 12.0);

        assert_eq!(42, fixture.id());
    }

    #[test]
    fn check_attack() {
        let outcome = Outcome::default();
        let fixture = Token::new(42, &outcome, 8, 50.0, 0.5, 0.25, 12.0);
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
        let outcome = Outcome::default();
        let fixture = Token::new(42, &outcome, 8, 50.0, 0.75, 0.25, 12.0);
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
    fn set_damage() {
        let outcome = Outcome::default();
        let mut fixture = Token::new(42, &outcome, 8, 50.0, 0.75, 0.25, 12.0);

        for _ in 0..49 {
            assert!(!fixture.set_damage(1.0));
        }

        for _ in 0..50 {
            assert!(fixture.set_damage(1.0));
        }

        assert!(catch_unwind(AssertUnwindSafe(|| fixture.set_damage(-0.1))).is_err());
    }
}
