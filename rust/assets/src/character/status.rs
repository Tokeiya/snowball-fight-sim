pub const STATUS_THRESHOLD: u8 = 8;
pub const TOTAL_STATUS: u8 = 25;

pub struct Status {
	accuracy: u8,
	agility: u8,
	dodge: u8,
	muscular: u8,
	bulk: u8,
}

impl Status {
	pub fn new(accuracy: u8, agility: u8, dodge: u8, muscular: u8, bulk: u8) -> Self {
		if accuracy >= STATUS_THRESHOLD {
			panic!("Accuracy must satisfy 5 <= x < 8.")
		}

		if agility >= STATUS_THRESHOLD {
			panic!("Agility must satisfy 5 <= x < 8.")
		}

		if dodge >= STATUS_THRESHOLD {
			panic!("Dodge must satisfy 5 <= x < 8.")
		}

		if muscular >= STATUS_THRESHOLD {
			panic!("Muscular must satisfy 5 <= x < 8.")
		}

		if bulk >= STATUS_THRESHOLD {
			panic!("Bulk must satisfy 5 <= x < 8.")
		}

		if accuracy + agility + dodge + muscular + bulk != TOTAL_STATUS {
			panic!(
				"Accuracy, Agility, Dodge, Muscular, and Bulk must satisfy 5 <= x < 8 and sum to eq 25."
			)
		}

		Self {
			accuracy,
			agility,
			dodge,
			muscular,
			bulk,
		}
	}

	pub fn accuracy(&self) -> u8 {
		self.accuracy
	}

	pub fn agility(&self) -> u8 {
		self.agility
	}

	pub fn dodge(&self) -> u8 {
		self.dodge
	}

	pub fn muscular(&self) -> u8 {
		self.muscular
	}

	pub fn bulk(&self) -> u8 {
		self.bulk
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::panic::catch_unwind;
	
	#[test]
	fn new() {
		let fixture = Status::new(6, 7, 3, 4, 5);
		assert_eq!(fixture.accuracy, 6);
		assert_eq!(fixture.agility, 7);
		assert_eq!(fixture.dodge, 3);
		assert_eq!(fixture.muscular, 4);
		assert_eq!(fixture.bulk, 5);

		assert!(catch_unwind(|| Status::new(8, 5, 5, 5, 5)).is_err());
		assert!(catch_unwind(|| Status::new(5, 8, 5, 5, 5)).is_err());
		assert!(catch_unwind(|| Status::new(5, 5, 8, 5, 5)).is_err());
		assert!(catch_unwind(|| Status::new(5, 5, 5, 8, 5)).is_err());
		assert!(catch_unwind(|| Status::new(5, 5, 5, 5, 8)).is_err());

		_ = Status::new(5, 5, 5, 5, 5);

		assert!(catch_unwind(|| Status::new(7, 7, 7, 7, 7)).is_err())
	}

	#[test]
	fn accuracy() {
		let fixture = Status {
			accuracy: 1,
			agility: 2,
			dodge: 3,
			muscular: 4,
			bulk: 5,
		};

		assert_eq!(fixture.accuracy(), 1);
	}

	#[test]
	fn agility() {
		let fixture = Status {
			accuracy: 1,
			agility: 2,
			dodge: 3,
			muscular: 4,
			bulk: 5,
		};

		assert_eq!(fixture.agility(), 2);
	}

	#[test]
	fn dodge() {
		let fixture = Status {
			accuracy: 1,
			agility: 2,
			dodge: 3,
			muscular: 4,
			bulk: 5,
		};

		assert_eq!(fixture.dodge(), 3);
	}

	#[test]
	fn muscular() {
		let fixture = Status {
			accuracy: 1,
			agility: 2,
			dodge: 3,
			muscular: 4,
			bulk: 5,
		};

		assert_eq!(fixture.muscular(), 4);
	}

	#[test]
	fn bulk() {
		let fixture = Status {
			accuracy: 1,
			agility: 2,
			dodge: 3,
			muscular: 4,
			bulk: 5,
		};

		assert_eq!(fixture.bulk(), 5);
	}
}
