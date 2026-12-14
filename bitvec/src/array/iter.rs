#![doc = include_str!("../../doc/array/iter.md")]

use core::{
	fmt::{
		self,
		Debug,
		Formatter,
	},
	iter::FusedIterator,
	ops::Range,
};

use tap::Pipe;
use wyz::comu::Const;

use funty::Integral;

use super::{
	BitArray,
	Mem,
};
use crate::{
	mem,
	order::{
		BitOrder,
		Lsb0,
		Msb0,
	},
	ptr::BitPtr,
	slice::BitSlice,
	store::BitStore,
	view::BitViewSized,
};

/// [Original](https://doc.rust-lang.org/std/primitive.array.html#impl-IntoIterator)
impl<A, O> IntoIterator for BitArray<A, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	type IntoIter = IntoIter<A, O>;
	type Item = <IntoIter<A, O> as Iterator>::Item;

	#[inline]
	fn into_iter(self) -> Self::IntoIter {
		IntoIter::new(self)
	}
}

/// A bit-array with the bits at the indices `iter` yields set, and the rest
/// clear: a set built from its members, as [`.iter_ones()`] lists them.
///
/// ## Panics
///
/// This panics if an index is past the array's bits.
///
/// ## Examples
///
/// ```rust
/// use bitvec::prelude::*;
///
/// let bits: BitArr!(for 16, in u16) = [1, 7, 8].into_iter().collect();
/// assert!(bits.iter_ones().eq([1, 7, 8]));
/// ```
///
/// [`.iter_ones()`]: crate::slice::BitSlice::iter_ones
impl<A, O> FromIterator<usize> for BitArray<A, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	#[inline]
	fn from_iter<I>(iter: I) -> Self
	where I: IntoIterator<Item = usize> {
		let mut this = Self::ZERO;
		for index in iter {
			this.set(index, true);
		}
		this
	}
}

/// [Original](https://doc.rust-lang.org/std/primitive.array.html#impl-IntoIterator-1)
#[cfg(not(tarpaulin_include))]
impl<'a, A, O> IntoIterator for &'a BitArray<A, O>
where
	O: BitOrder,
	A: 'a + BitViewSized,
{
	type IntoIter = <&'a BitSlice<A::Store, O> as IntoIterator>::IntoIter;
	type Item = <&'a BitSlice<A::Store, O> as IntoIterator>::Item;

	#[inline]
	fn into_iter(self) -> Self::IntoIter {
		self.as_bitslice().into_iter()
	}
}

/// [Original](https://doc.rust-lang.org/std/primitive.array.html#impl-IntoIterator-2)
#[cfg(not(tarpaulin_include))]
impl<'a, A, O> IntoIterator for &'a mut BitArray<A, O>
where
	O: BitOrder,
	A: 'a + BitViewSized,
{
	type IntoIter = <&'a mut BitSlice<A::Store, O> as IntoIterator>::IntoIter;
	type Item = <&'a mut BitSlice<A::Store, O> as IntoIterator>::Item;

	#[inline]
	fn into_iter(self) -> Self::IntoIter {
		self.as_mut_bitslice().into_iter()
	}
}

#[derive(Clone)]
#[doc = include_str!("../../doc/array/IntoIter.md")]
pub struct IntoIter<A, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	/// The bit-array being iterated.
	array: BitArray<A, O>,
	/// The indices in `.array` that have not yet been yielded.
	///
	/// This range is always a strict subset of `0 .. self.array.len()`.
	alive: Range<usize>,
}

impl<A, O> IntoIter<A, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	/// Converts a bit-array into its iterator.
	///
	/// The [`.into_iter()`] method on bit-arrays forwards to this. While
	/// `BitArray` does deref to `&/mut BitSlice`, which also has
	/// `.into_iter()`, this behavior has always been present alongside
	/// `BitArray` and there is no legacy forwarding to preserve.
	///
	/// ## Original
	///
	/// [`IntoIter::new`](core::array::IntoIter::new)s
	#[inline]
	pub fn new(array: BitArray<A, O>) -> Self {
		Self {
			array,
			alive: 0 .. mem::bits_of::<A>(),
		}
	}

	/// Views the remaining unyielded bits in the iterator.
	///
	/// ## Original
	///
	/// [`IntoIter::as_slice`](core::array::IntoIter::as_slice)
	#[inline]
	pub fn as_bitslice(&self) -> &BitSlice<A::Store, O> {
		unsafe { self.array.as_bitslice().get_unchecked(self.alive.clone()) }
	}

	#[inline]
	#[cfg(not(tarpaulin_include))]
	#[deprecated = "use `.as_bitslice()` instead"]
	#[allow(missing_docs, clippy::missing_docs_in_private_items)]
	pub fn as_slice(&self) -> &BitSlice<A::Store, O> {
		self.as_bitslice()
	}

	/// Mutably views the remaining unyielded bits in the iterator.
	///
	/// ## Original
	///
	/// [`IntoIter::as_mut_slice`](core::array::IntoIter::as_mut_slice)
	#[inline]
	pub fn as_mut_bitslice(&mut self) -> &mut BitSlice<A::Store, O> {
		unsafe {
			self.array
				.as_mut_bitslice()
				.get_unchecked_mut(self.alive.clone())
		}
	}

	#[inline]
	#[cfg(not(tarpaulin_include))]
	#[deprecated = "use `.as_bitslice_mut()` instead"]
	#[allow(missing_docs, clippy::missing_docs_in_private_items)]
	pub fn as_mut_slice(&mut self) -> &mut BitSlice<A::Store, O> {
		self.as_mut_bitslice()
	}

	/// Gets a bit from the bit-array.
	#[inline]
	fn get(&self, index: usize) -> bool {
		unsafe {
			self.array
				.as_raw_slice()
				.pipe(BitPtr::<Const, A::Store, O>::from_slice)
				.add(index)
				.read()
		}
	}
}

#[cfg(not(tarpaulin_include))]
impl<A, O> Debug for IntoIter<A, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	fn fmt(&self, fmt: &mut Formatter) -> fmt::Result {
		fmt.debug_tuple("IntoIter")
			.field(&self.as_bitslice())
			.finish()
	}
}

impl<A, O> Iterator for IntoIter<A, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	type Item = bool;

	easy_iter!();

	#[inline]
	fn next(&mut self) -> Option<Self::Item> {
		self.alive.next().map(|idx| self.get(idx))
	}

	#[inline]
	fn nth(&mut self, n: usize) -> Option<Self::Item> {
		self.alive.nth(n).map(|idx| self.get(idx))
	}
}

impl<A, O> DoubleEndedIterator for IntoIter<A, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	#[inline]
	fn next_back(&mut self) -> Option<Self::Item> {
		self.alive.next_back().map(|idx| self.get(idx))
	}

	#[inline]
	fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
		self.alive.nth_back(n).map(|idx| self.get(idx))
	}
}

impl<A, O> ExactSizeIterator for IntoIter<A, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	#[inline]
	fn len(&self) -> usize {
		self.alive.len()
	}
}

impl<A, O> FusedIterator for IntoIter<A, O>
where
	A: BitViewSized,
	O: BitOrder,
{
}

/// The indices of a bit-array's set bits, from [`BitArray::iter_ones()`]: a
/// copy of its elements, each bit cleared as it is yielded. Each step is a
/// count of the zeros in the first (or last) element with any bit left, as a
/// set's members are found in C - no bit-slice, and no domain.
pub struct IterOnes<A, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	bits:  BitArray<A, O>,
	/// The elements of `bits` that may still have bits set.
	alive: Range<usize>,
}

/// A bit-array's [`.iter_ones()`], for code that has a bit-array without
/// knowing which: through `Deref`, it would get the bit-slice's.
///
/// [`.iter_ones()`]: BitArray::iter_ones
pub trait Ones {
	/// The iterator, an element at a time.
	type Iter: DoubleEndedIterator<Item = usize> + ExactSizeIterator;

	/// Iterates over the indices of the set bits.
	fn iter_ones(&self) -> Self::Iter;
}

/// `IterOnes` for the orderings whose bit numbers are counts of zeros: where
/// in element `$v` its first and last set bits are, and the index of the bit
/// at position `$p`.
macro_rules! iter_ones {
	($($o:ty => |$v:ident| $first:expr, $last:expr, |$p:ident| $index:expr);+ $(;)?) => { $(
		impl<A> BitArray<A, $o>
		where A: BitViewSized
		{
			/// Iterates over the indices of the set bits, an element at a time.
			///
			/// The bit-slice's [`.iter_ones()`] for a bit-array: the same
			/// indices, without its bit-slice.
			///
			/// ## Examples
			///
			/// ```rust
			/// use bitvec::prelude::*;
			///
			#[doc = concat!("let bits = bitarr![u16, ", stringify!($o), "; 0, 1, 0, 0, 1];")]
			/// assert!(bits.iter_ones().eq([1, 4]));
			/// assert!(bits.iter_ones().rev().eq([4, 1]));
			/// ```
			///
			/// [`.iter_ones()`]: crate::slice::BitSlice::iter_ones
			#[inline]
			pub fn iter_ones(&self) -> IterOnes<A, $o> {
				IterOnes {
					bits:  self.clone(),
					alive: 0 .. self.as_raw_slice().len(),
				}
			}

			/// The index of the first set bit, as [`.iter_ones()`] finds it.
			///
			/// [`.iter_ones()`]: Self::iter_ones
			#[inline]
			pub fn first_one(&self) -> Option<usize> {
				self.iter_ones().next()
			}

			/// The index of the last set bit, as [`.iter_ones()`] finds it.
			///
			/// [`.iter_ones()`]: Self::iter_ones
			#[inline]
			pub fn last_one(&self) -> Option<usize> {
				self.iter_ones().next_back()
			}
		}

		impl<A> Ones for BitArray<A, $o>
		where A: BitViewSized
		{
			type Iter = IterOnes<A, $o>;

			#[inline]
			fn iter_ones(&self) -> IterOnes<A, $o> {
				BitArray::<A, $o>::iter_ones(self)
			}
		}

		impl<A> Iterator for IterOnes<A, $o>
		where A: BitViewSized
		{
			type Item = usize;

			#[inline]
			fn next(&mut self) -> Option<usize> {
				while let Some(i) = self.alive.clone().next() {
					let elem = &mut self.bits.as_raw_mut_slice()[i];
					let $v = elem.load_value();
					if $v != <Mem<A> as Integral>::ZERO {
						let $p = $first;
						elem.store_value($v & !(<Mem<A> as Integral>::ONE << $p));
						return Some(i * mem::bits_of::<Mem<A>>() + $index as usize);
					}
					self.alive.start += 1;
				}
				None
			}

			#[inline]
			fn size_hint(&self) -> (usize, Option<usize>) {
				let len = self.len();
				(len, Some(len))
			}
		}

		impl<A> DoubleEndedIterator for IterOnes<A, $o>
		where A: BitViewSized
		{
			#[inline]
			fn next_back(&mut self) -> Option<usize> {
				while let Some(i) = self.alive.clone().next_back() {
					let elem = &mut self.bits.as_raw_mut_slice()[i];
					let $v = elem.load_value();
					if $v != <Mem<A> as Integral>::ZERO {
						let $p = $last;
						elem.store_value($v & !(<Mem<A> as Integral>::ONE << $p));
						return Some(i * mem::bits_of::<Mem<A>>() + $index as usize);
					}
					self.alive.end -= 1;
				}
				None
			}
		}

		impl<A> ExactSizeIterator for IterOnes<A, $o>
		where A: BitViewSized
		{
			#[inline]
			fn len(&self) -> usize {
				self.bits.as_raw_slice()[self.alive.clone()]
					.iter()
					.map(|e| e.load_value().count_ones() as usize)
					.sum()
			}
		}

		impl<A> FusedIterator for IterOnes<A, $o>
		where A: BitViewSized
		{
		}
	)+ };
}

iter_ones! {
	Lsb0 => |v| v.trailing_zeros(), <Mem<A> as Integral>::BITS - 1 - v.leading_zeros(),
		|p| p;
	Msb0 => |v| <Mem<A> as Integral>::BITS - 1 - v.leading_zeros(), v.trailing_zeros(),
		|p| <Mem<A> as Integral>::BITS - 1 - p;
}
