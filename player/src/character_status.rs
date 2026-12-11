use anyhow::{Result, bail};

pub const STATUS_THRESHOLD: u8 = 8;

pub struct Status {
    accuracy: u8,
    agility: u8,
    dodge: u8,
    muscular: u8,
    bulk: u8,
}

impl Status {
    pub fn try_new(accuracy: u8, agility: u8, dodge: u8, muscular: u8, bulk: u8) -> Result<Self> {
        if accuracy >= STATUS_THRESHOLD {
            bail!("Accuracy must satisfy 0 <= x < 8.")
        }

        if agility >= STATUS_THRESHOLD {
            bail!("Agility must satisfy 0 <= x < 8.")
        }

        if dodge >= STATUS_THRESHOLD {
            bail!("Dodge must satisfy 0 <= x < 8.")
        }

        if muscular >= STATUS_THRESHOLD {
            bail!("Muscular must satisfy 0 <= x < 8.")
        }

        if bulk >= STATUS_THRESHOLD {
            bail!("Bulk must satisfy 0 <= x < 8.")
        }

        Ok(Self {
            accuracy,
            agility,
            dodge,
            muscular,
            bulk,
        })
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
	
	#[test]
    fn try_new() {
        let fixture = Status::try_new(1, 2, 3, 4, 5).unwrap();
        assert_eq!(fixture.accuracy, 1);
        assert_eq!(fixture.agility, 2);
        assert_eq!(fixture.dodge, 3);
        assert_eq!(fixture.muscular, 4);
        assert_eq!(fixture.bulk, 5);

        assert!(Status::try_new(8, 0, 0, 0, 0).is_err());
        assert!(Status::try_new(0, 8, 0, 0, 0).is_err());
        assert!(Status::try_new(0, 0, 8, 0, 0).is_err());
        assert!(Status::try_new(0, 0, 0, 8, 0).is_err());
        assert!(Status::try_new(0, 0, 0, 0, 8).is_err());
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
