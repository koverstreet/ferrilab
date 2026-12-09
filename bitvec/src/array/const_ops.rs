//! Constant construction and set operations for bit-arrays of the primitive
//! integers, in the two built-in orderings.
//!
//! The generic API reaches the bits through the `BitStore` and `BitOrder`
//! traits, whose methods can't be called in a `const fn` on stable Rust. With
//! the store and the order concrete, the bit arithmetic is known, so these can
//! be: a bit-array can be built, combined and tested in a `const`.

use super::BitArray;
use crate::order::{
	Lsb0,
	Msb0,
};

/// Writes the `const fn`s for `BitArray<[$t; N], $o>`, given `$mask`, the
/// selector of bit `$i` within its element.
macro_rules! const_ops {
	($($t:ty, $o:ty => |$i:ident| $mask:expr);+ $(;)?) => { $(
		impl<const N: usize> BitArray<[$t; N], $o> {
			/// This bit-array, with the bit at `index` set.
			///
			/// ## Panics
			///
			/// This panics if `index` is out of bounds.
			///
			/// ## Examples
			///
			/// ```rust
			/// use bitvec::prelude::*;
			///
			#[doc = concat!(
				"const BITS: BitArray<[", stringify!($t), "; 2], ", stringify!($o), "> =\n",
				"    BitArray::<[", stringify!($t), "; 2], ", stringify!($o), ">::ZERO.with(1).with(9);"
			)]
			/// assert!(BITS.test(1) && BITS.test(9) && !BITS.test(2));
			/// ```
			#[inline]
			pub const fn with(mut self, index: usize) -> Self {
				let bits = <$t>::BITS as usize;
				let $i = index % bits;
				self.data[index / bits] |= $mask;
				self
			}

			/// This bit-array, with the bit at `index` cleared.
			///
			/// ## Panics
			///
			/// This panics if `index` is out of bounds.
			#[inline]
			pub const fn without(mut self, index: usize) -> Self {
				let bits = <$t>::BITS as usize;
				let $i = index % bits;
				self.data[index / bits] &= !$mask;
				self
			}

			/// Tests the bit at `index`: `false` when it is out of bounds,
			/// as [`BitSlice::test()`] has it.
			///
			/// [`BitSlice::test()`]: crate::slice::BitSlice::test
			#[inline]
			pub const fn test(&self, index: usize) -> bool {
				let bits = <$t>::BITS as usize;
				let $i = index % bits;
				index / bits < N && self.data[index / bits] & $mask != 0
			}

			/// How many bits are set.
			#[inline]
			pub const fn count_ones(&self) -> usize {
				let (mut w, mut n) = (0, 0);
				while w < N {
					n += self.data[w].count_ones() as usize;
					w += 1;
				}
				n
			}

			/// The bits set in either.
			#[inline]
			pub const fn union(mut self, other: Self) -> Self {
				let mut w = 0;
				while w < N {
					self.data[w] |= other.data[w];
					w += 1;
				}
				self
			}

			/// The bits set in both.
			#[inline]
			pub const fn intersection(mut self, other: Self) -> Self {
				let mut w = 0;
				while w < N {
					self.data[w] &= other.data[w];
					w += 1;
				}
				self
			}

			/// The bits set in this one and not in `other`.
			#[inline]
			pub const fn difference(mut self, other: Self) -> Self {
				let mut w = 0;
				while w < N {
					self.data[w] &= !other.data[w];
					w += 1;
				}
				self
			}
		}
	)+ };
}

const_ops! {
	u8, Lsb0 => |i| 1 << i;
	u16, Lsb0 => |i| 1 << i;
	u32, Lsb0 => |i| 1 << i;
	usize, Lsb0 => |i| 1 << i;
	u8, Msb0 => |i| 1 << (u8::BITS as usize - 1 - i);
	u16, Msb0 => |i| 1 << (u16::BITS as usize - 1 - i);
	u32, Msb0 => |i| 1 << (u32::BITS as usize - 1 - i);
	usize, Msb0 => |i| 1 << (usize::BITS as usize - 1 - i);
}

#[cfg(target_pointer_width = "64")]
const_ops! {
	u64, Lsb0 => |i| 1 << i;
	u64, Msb0 => |i| 1 << (u64::BITS as usize - 1 - i);
}
