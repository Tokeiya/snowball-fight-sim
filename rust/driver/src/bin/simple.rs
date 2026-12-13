use assets::character::*;
use assets::field::*;
use assets::matching::Tokenizer as _;
use assets::sample_tokenizer::Tokenizer;
use driver::round_robbin::RoundRobbin;
use dsv_writer::{NewLine, ToDsv};
use rand::prelude::*;
use rand::rng;
use rayon::prelude::*;
use std::fs::File;
use std::sync::atomic::{AtomicUsize, Ordering};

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

	vec
}

fn main() {
	let scr = generate();
	let round = RoundRobbin::new(scr.as_slice());
	let cnt = AtomicUsize::default();

	round.par_bridge().for_each(|(l, r)| {
		let mut rng = rng();
		let mut t = Tokenizer;
		let f = SimpleField;

		for _ in 0..1000 {
			f.battle(&mut rng, &l, &r, &mut t);
		}

		let c = cnt.fetch_add(1, Ordering::Relaxed);

		if c & 0x1f_ff == 0 {
			println!("{c}/428_275 {:.2}%", (c as f64) / 428275.0 * 100.0);
		}
	});

	let file = File::create("output.tsv").unwrap();
	let mut writer = dsv_writer::RawWriter::try_new(file, '\t', NewLine::Lf).unwrap();

	Character::write_header(&mut writer).unwrap();

	for elem in scr.iter() {
		elem.to_dsv(&mut writer).unwrap();
	}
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
