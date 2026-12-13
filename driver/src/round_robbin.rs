use rayon::iter::plumbing::{Folder, UnindexedConsumer, UnindexedProducer};
use rayon::prelude::*;

pub struct RoundRobbin<'a, T: Sync + 'a> {
	scr: &'a [T],
	left: usize,
	right: usize,
}

impl<'a, T: Sync + 'a> RoundRobbin<'a, T> {
	pub fn new(scr: &'a [T]) -> Self {
		Self {
			scr,
			left: 0,
			right: 0,
		}
	}

	fn next_idx(&mut self) -> Option<()> {
		self.right += 1;

		if self.right >= self.scr.len() {
			self.left += 1;
			if self.left >= self.scr.len() {
				self.left = self.scr.len();
				self.right = self.scr.len();
				None
			} else {
				self.right = self.left;
				self.next_idx()
			}
		} else {
			Some(())
		}
	}
}

impl<'a, T: Sync + 'a> Iterator for RoundRobbin<'a, T> {
	type Item = (&'a T, &'a T);

	fn next(&mut self) -> Option<Self::Item> {
		self.next_idx()?;
		Some((&self.scr[self.left], &self.scr[self.right]))
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::ptr::eq;
	#[test]
	fn new() {
		let scr: Vec<usize> = (0..10).collect();

		let fixture = RoundRobbin::new(scr.as_slice());
		assert!(eq(fixture.scr, scr.as_slice()));
		assert_eq!(fixture.right, 0);
		assert_eq!(fixture.left, 0);
	}

	#[test]
	fn next() {
		let scr: Vec<usize> = (0..10).collect();
		let fixture = RoundRobbin::new(scr.as_slice());
		assert_eq!(fixture.count(), 45);

		let fixture = RoundRobbin::new(scr.as_slice());

		for (&l, &r) in fixture {
			assert!(l < r)
		}
	}
}
