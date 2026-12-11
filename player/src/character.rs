use super::character_outcome::Outcome;
use super::character_status::Status;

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
}

#[cfg(test)]
mod tests {
	use super::*;
	
	#[test]
    fn new() {
        let fixture = Character::new(
            42,
            Outcome::default(),
            Status::try_new(1, 2, 3, 4, 5).unwrap(),
        );

        assert_eq!(42, fixture.id);
        assert_eq!(5, fixture.status.bulk());
        assert_eq!(0, fixture.outcome.draws());
    }

    #[test]
    fn id() {
        let fixture = Character::new(
            42,
            Outcome::default(),
            Status::try_new(1, 2, 3, 4, 5).unwrap(),
        );

        assert_eq!(42, fixture.id());
    }

    #[test]
    fn outcome() {
        let fixture = Character::new(
            42,
            Outcome::default(),
            Status::try_new(1, 2, 3, 4, 5).unwrap(),
        );

        let actual = fixture.outcome();
        actual.increment_draws();
        assert_eq!(1, actual.draws());
    }

    #[test]
    fn status() {
        let fixture = Character::new(
            42,
            Outcome::default(),
            Status::try_new(1, 2, 3, 4, 5).unwrap(),
        );

        let actual = fixture.status();
        assert_eq!(5, actual.bulk());
    }
}
