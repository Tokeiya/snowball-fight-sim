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
	
	pub fn add_wins(&self,value:u32)->u32{
		self.wins.fetch_add(value,Ordering::Relaxed).wrapping_add(value)
	}
	
	pub fn add_draws(&self,value:u32)->u32{
		self.draws.fetch_add(value,Ordering::Relaxed).wrapping_add(value)
	}
	
	pub fn add_losses(&self,value:u32)->u32{
		self.losses.fetch_add(value,Ordering::Relaxed).wrapping_add(value)
	}

	pub fn increment_wins(&self) -> u32 {
		self.add_wins(1)
	}

	pub fn increment_draws(&self) -> u32 {
		self.add_draws(1)
	}

	pub fn increment_losses(&self) -> u32 {
		self.add_losses(1)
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
			assert_eq!(fixture.increment_wins(), i + 1);
		}
	}

	#[test]
	fn increment_draws() {
		let fixture = fixture();

		for i in 0..10 {
			assert_eq!(i, fixture.draws.load(Ordering::Relaxed));
			assert_eq!(fixture.increment_draws(), i + 1);
		}
	}

	#[test]
	fn increment_losses() {
		let fixture = fixture();

		for i in 0..10 {
			assert_eq!(i, fixture.losses.load(Ordering::Relaxed));
			assert_eq!(fixture.increment_losses(), i + 1);
		}
	}
	
	#[test]
	fn add_wins() {
		let fixture=fixture();
		
		assert_eq!(fixture.add_wins(20),20);
		assert_eq!(fixture.add_wins(42),62);
	}
	
	#[test]
	fn add_draws() {
		let fixture=fixture();

		assert_eq!(fixture.add_draws(20),20);
		assert_eq!(fixture.add_draws(42),62);
	}
	
	#[test]
	fn add_losses() {
		let fixture=fixture();
		
		assert_eq!(fixture.add_losses(20),20);
		assert_eq!(fixture.add_losses(42),62);
	}
}
