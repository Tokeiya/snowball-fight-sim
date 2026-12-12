use assets::character::*;
use assets::matching::Tokenizer as _;
use rayon::prelude::*;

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

struct Indexes {
	pub left: usize,
	pub right: usize,
}

struct IndexIter {
	left: usize,
	right: usize,
}

impl Default for IndexIter {
	fn default() -> Self {
		Self {
			left: usize::MAX,
			right: usize::MAX,
		}
	}
}

fn par_combinations(len: usize) -> impl ParallelIterator<Item = Indexes> {
	(0..len).into_par_iter().flat_map(move |left| {
		((left + 1)..len)
			.into_par_iter()
			.map(move |right| Indexes { left, right })
	})
}
fn main() {
	println!("{}", generate().len())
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
