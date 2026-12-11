use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Default)]
pub struct Outcome {
    wins: AtomicU32,
    draws: AtomicU32,
    losses: AtomicU32,
}

impl Outcome {
    pub fn wins(&self) -> u32 {
        self.wins.load(Ordering::Relaxed)
    }

    pub fn draws(&self) -> u32 {
        self.draws.load(Ordering::Relaxed)
    }

    pub fn losses(&self) -> u32 {
        self.losses.load(Ordering::Relaxed)
    }

    pub fn increment_wins(&self) {
        self.wins.fetch_add(1, Ordering::Relaxed);
    }

    pub fn increment_draws(&self) {
        self.draws.fetch_add(1, Ordering::Relaxed);
    }

    pub fn increment_losses(&self) {
        self.losses.fetch_add(1, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
	use super::*;
	
	fn fixture() -> Outcome {
        Outcome {
            wins: AtomicU32::default(),
            draws: AtomicU32::default(),
            losses: AtomicU32::default(),
        }
    }
    #[test]
    fn default() {
        let fixture = Outcome::default();
        assert_eq!(fixture.wins.load(Ordering::Relaxed), 0);
        assert_eq!(fixture.draws.load(Ordering::Relaxed), 0);
        assert_eq!(fixture.losses.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn wins() {
        let fixture = fixture();

        for i in 0..10 {
            assert_eq!(i, fixture.wins());
            fixture.wins.fetch_add(1, Ordering::Relaxed);
        }
    }

    #[test]
    fn draws() {
        let fixture = fixture();

        for i in 0..10 {
            assert_eq!(i, fixture.draws());
            fixture.draws.fetch_add(1, Ordering::Relaxed);
        }
    }

    #[test]
    fn losses() {
        let fixture = fixture();

        for i in 0..10 {
            assert_eq!(i, fixture.losses());
            fixture.losses.fetch_add(1, Ordering::Relaxed);
        }
    }

    #[test]
    fn increment_wins() {
        let fixture = fixture();

        for i in 0..10 {
            assert_eq!(i, fixture.wins.load(Ordering::Relaxed));
            fixture.increment_wins();
        }
    }

    #[test]
    fn increment_draws() {
        let fixture = fixture();

        for i in 0..10 {
            assert_eq!(i, fixture.draws.load(Ordering::Relaxed));
            fixture.increment_draws();
        }
    }

    #[test]
    fn increment_losses() {
        let fixture = fixture();

        for i in 0..10 {
            assert_eq!(i, fixture.losses.load(Ordering::Relaxed));
            fixture.increment_losses();
        }
    }
}
