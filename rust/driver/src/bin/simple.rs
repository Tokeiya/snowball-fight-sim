use assets::character::*;
use assets::field::*;
use assets::sample_tokenizer::Tokenizer;
use driver::round_robbin::RoundRobbin;
use dsv_writer::{Encoder, NewLine, ToDsv, ToDsvResult};
use rand::rng;
use rayon::prelude::*;
use std::fs::File;
use std::sync::atomic::{AtomicUsize, Ordering};
use clap::Parser;

#[derive(Parser,Debug)]
#[command(version,about,long_about=None)]
pub struct Args{
	#[arg(short,long)]
	pub iteration:usize
}


struct MatchOutcome{
	left_id:u32,
	right_id:u32,
	left_wins:u16,
	right_wins:u16,
	draws:u16
}

impl dsv_writer::ToDsv for MatchOutcome{
	type Error = std::io::Error;
	
	fn to_dsv<T: Encoder>(&self, writer: &mut T) -> ToDsvResult<(), Self::Error> {
		writer.write_value_field(&self.left_id)?;
		writer.write_value_field(&self.right_id)?;
		writer.write_value_field(&self.left_wins)?;
		writer.write_value_field(&self.right_wins)?;
		writer.write_value_field(&self.draws)?;
		Ok(())
	}
}


fn generate() -> Vec<Character> {
	let mut vec = Vec::<Character>::new();
	let mut id = 0;

	for acc in 0..STATUS_THRESHOLD {
		for agi in 0..STATUS_THRESHOLD {
			for dge in 0..STATUS_THRESHOLD {
				for msl in 0..STATUS_THRESHOLD {
					for blk in 0..STATUS_THRESHOLD {
						if acc + agi + dge + msl + blk != TOTAL_STATUS {
							continue;
						} else {
							id += 1;
							let status = Status::new(acc, agi, dge, msl, blk);
							let outcome = Outcome::default();

							vec.push(Character::new(id, outcome, status))
						}
					}
				}
			}
		}
	}
	println!("{}",vec.len());
	vec
}

fn main() {
	
	let arg=Args::parse();
	
	
	let mut wtr=dsv_writer::RawWriter::try_new(File::create(format!("outcomes_{}.tsv",arg.iteration)).unwrap(),'\t',NewLine::Lf).unwrap();
	wtr.write_str_field("left_id").unwrap();
	wtr.write_str_field("right_id").unwrap();
	wtr.write_str_field("left_wins").unwrap();
	wtr.write_str_field("right_wins").unwrap();
	wtr.write_str_field("draws").unwrap();
	
	wtr.end_of_record().unwrap();
	
	let mut wtr=dsv_writer::share_writer::ShareWriter::<MatchOutcome>::new(wtr,1000);
	
	let scr = generate();
	let round = RoundRobbin::new(scr.as_slice());
	let cnt = AtomicUsize::default();
	
	let ttl=2_476_245usize;
	
	round.par_bridge().for_each(|(l, r)| {
		let mut rng = rng();
		let mut t = Tokenizer;
		let f = SimpleField;
	
		let mut outcome=MatchOutcome{
			left_id:l.id(),
			right_id:r.id(),
			left_wins:0,
			right_wins:0,
			draws:0
		};
	
		for _ in 0..arg.iteration {
			let winner=f.battle(&mut rng, &l, &r, &mut t);
	
			match winner {
				Winner::Left => {outcome.left_wins+=1},
				Winner::Right => {outcome.right_wins+=1}
				Winner::Draw => {outcome.draws+=1}
			}
		}
	
		wtr.tx().send(outcome).unwrap();
		let c = cnt.fetch_add(1, Ordering::Relaxed);
	
		if c & 0x1f_ff == 0 {
			println!("{c}/{ttl} {:.2}%", (c as f64) / (ttl as f64) * 100.0);
		}
	});
	
	let file = File::create( format!("players_{}.tsv",arg.iteration)).unwrap();
	let mut writer = dsv_writer::RawWriter::try_new(file, '\t', NewLine::Lf).unwrap();
	
	Character::write_header(&mut writer).unwrap();
	
	for elem in scr.iter() {
		elem.to_dsv(&mut writer).unwrap();
	}
	
	wtr.dispose();
}

#[cfg(test)]
mod tests {
	use super::*;
	
	#[test]
	fn generate_test() {
		let actual = generate();

		println!("{}", actual.len());

		for elem in actual.iter() {
			let sum = elem.status().bulk()
				+ elem.status().muscular()
				+ elem.status().dodge()
				+ elem.status().agility()
				+ elem.status().accuracy();
			assert_eq!(sum, TOTAL_STATUS);
		}
	}
}
