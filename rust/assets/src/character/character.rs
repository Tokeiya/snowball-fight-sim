use super::outcome::Outcome;
use super::status::Status;
use dsv_writer::{Encoder, ToDsv, ToDsvResult};

pub struct Character {
	id: u32,
	outcome: Outcome,
	status: Status,
}

impl Character {
	pub fn new(id: u32, outcome: Outcome, status: Status) -> Self {
		Self {
			id,
			outcome,
			status,
		}
	}

	pub fn id(&self) -> u32 {
		self.id
	}

	pub fn outcome(&self) -> &Outcome {
		&self.outcome
	}

	pub fn status(&self) -> &Status {
		&self.status
	}

	pub fn write_header(writer: &mut impl Encoder) -> ToDsvResult<(), std::io::Error> {
		writer.write_str_field("id")?;
		writer.write_str_field("accuracy")?;
		writer.write_str_field("agility")?;
		writer.write_str_field("dodge")?;
		writer.write_str_field("muscular")?;
		writer.write_str_field("bulk")?;
		writer.write_str_field("wins")?;
		writer.write_str_field("draws")?;
		writer.write_str_field("losses")?;
		writer.end_of_record()?;

		Ok(())
	}
}

impl ToDsv for Character {
	type Error = std::io::Error;

	fn to_dsv<T: Encoder>(&self, writer: &mut T) -> ToDsvResult<(), Self::Error> {
		writer.write_value_field(&self.id)?;

		writer.write_value_field(&self.status.accuracy())?;
		writer.write_value_field(&self.status.agility())?;
		writer.write_value_field(&self.status.dodge())?;
		writer.write_value_field(&self.status.muscular())?;
		writer.write_value_field(&self.status.bulk())?;

		writer.write_value_field(&self.outcome.wins())?;
		writer.write_value_field(&self.outcome.draws())?;
		writer.write_value_field(&self.outcome.losses())?;
		writer.end_of_record()?;

		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	
	#[test]
	fn new() {
		let fixture = Character::new(42, Outcome::default(), Status::new(5, 5, 5, 5, 5));

		assert_eq!(42, fixture.id);
		assert_eq!(5, fixture.status.bulk());
		assert_eq!(0, fixture.outcome.draws());
	}

	#[test]
	fn id() {
		let fixture = Character::new(42, Outcome::default(), Status::new(5, 5, 5, 5, 5));

		assert_eq!(42, fixture.id());
	}

	#[test]
	fn outcome() {
		let fixture = Character::new(42, Outcome::default(), Status::new(5, 5, 5, 5, 5));

		let actual = fixture.outcome();
		actual.increment_draws();
		assert_eq!(1, actual.draws());
	}

	#[test]
	fn status() {
		let fixture = Character::new(42, Outcome::default(), Status::new(5, 5, 5, 5, 5));

		let actual = fixture.status();
		assert_eq!(5, actual.bulk());
	}
}
