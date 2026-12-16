use std::fmt::{Display, Formatter};
use crate::character::*;
use crate::matching::*;
use rand::prelude::*;



#[derive(Debug,Clone,Copy,Eq, PartialEq)]
pub enum Winner{
	Left,
	Right,
	Draw
}

impl Display for Winner{
	fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
		match self {
			Winner::Left =>{write!(f,"left")?},
			Winner::Right => {write!(f,"right")?},
			Winner::Draw => {write!(f,"draw")?}
		};
		
		Ok(())
	}
}

pub trait Field {
	fn battle(
		&self,
		rng: &mut impl Rng,
		left: &Character,
		right: &Character,
		tokenizer: &mut impl Tokenizer,
	)->Winner;
}
