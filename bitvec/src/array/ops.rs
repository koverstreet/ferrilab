//! Operator trait implementations for bit-arrays.

use core::ops::{
	BitAnd,
	BitAndAssign,
	BitOr,
	BitOrAssign,
	BitXor,
	BitXorAssign,
	Deref,
	DerefMut,
	Index,
	IndexMut,
	Not,
};

use super::BitArray;
#[cfg(feature = "alloc")]
use crate::{
	boxed::BitBox,
	vec::BitVec,
};
use crate::{
	order::BitOrder,
	slice::BitSlice,
	store::BitStore,
	view::BitViewSized,
};

#[cfg(not(tarpaulin_include))]
impl<A, O> BitAndAssign<BitArray<A, O>> for BitSlice<A::Store, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	#[inline]
	fn bitand_assign(&mut self, rhs: BitArray<A, O>) {
		*self &= rhs.as_bitslice()
	}
}

#[cfg(not(tarpaulin_include))]
impl<A, O> BitAndAssign<&BitArray<A, O>> for BitSlice<A::Store, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	#[inline]
	fn bitand_assign(&mut self, rhs: &BitArray<A, O>) {
		*self &= rhs.as_bitslice()
	}
}

impl<A, O, Rhs> BitAnd<Rhs> for BitArray<A, O>
where
	A: BitViewSized,
	O: BitOrder,
	Self: BitAndAssign<Rhs>,
{
	type Output = Self;

	#[inline]
	fn bitand(mut self, rhs: Rhs) -> Self::Output {
		self &= rhs;
		self
	}
}

#[cfg(not(tarpaulin_include))]
impl<A, O> BitOrAssign<BitArray<A, O>> for BitSlice<A::Store, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	#[inline]
	fn bitor_assign(&mut self, rhs: BitArray<A, O>) {
		*self |= rhs.as_bitslice()
	}
}

#[cfg(not(tarpaulin_include))]
impl<A, O> BitOrAssign<&BitArray<A, O>> for BitSlice<A::Store, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	#[inline]
	fn bitor_assign(&mut self, rhs: &BitArray<A, O>) {
		*self |= rhs.as_bitslice()
	}
}

impl<A, O, Rhs> BitOr<Rhs> for BitArray<A, O>
where
	A: BitViewSized,
	O: BitOrder,
	Self: BitOrAssign<Rhs>,
{
	type Output = Self;

	#[inline]
	fn bitor(mut self, rhs: Rhs) -> Self::Output {
		self |= rhs;
		self
	}
}

#[cfg(not(tarpaulin_include))]
impl<A, O> BitXorAssign<BitArray<A, O>> for BitSlice<A::Store, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	#[inline]
	fn bitxor_assign(&mut self, rhs: BitArray<A, O>) {
		*self ^= rhs.as_bitslice()
	}
}

#[cfg(not(tarpaulin_include))]
impl<A, O> BitXorAssign<&BitArray<A, O>> for BitSlice<A::Store, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	#[inline]
	fn bitxor_assign(&mut self, rhs: &BitArray<A, O>) {
		*self ^= rhs.as_bitslice()
	}
}

impl<A, O, Rhs> BitXor<Rhs> for BitArray<A, O>
where
	A: BitViewSized,
	O: BitOrder,
	Self: BitXorAssign<Rhs>,
{
	type Output = Self;

	#[inline]
	fn bitxor(mut self, rhs: Rhs) -> Self::Output {
		self ^= rhs;
		self
	}
}

impl<A, O> Deref for BitArray<A, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	type Target = BitSlice<A::Store, O>;

	#[inline]
	fn deref(&self) -> &Self::Target {
		self.as_bitslice()
	}
}

impl<A, O> DerefMut for BitArray<A, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	#[inline]
	fn deref_mut(&mut self) -> &mut Self::Target {
		self.as_mut_bitslice()
	}
}

impl<A, O, Idx> Index<Idx> for BitArray<A, O>
where
	A: BitViewSized,
	O: BitOrder,
	BitSlice<A::Store, O>: Index<Idx>,
{
	type Output = <BitSlice<A::Store, O> as Index<Idx>>::Output;

	#[inline]
	fn index(&self, index: Idx) -> &Self::Output {
		&self.as_bitslice()[index]
	}
}

impl<A, O, Idx> IndexMut<Idx> for BitArray<A, O>
where
	A: BitViewSized,
	O: BitOrder,
	BitSlice<A::Store, O>: IndexMut<Idx>,
{
	#[inline]
	fn index_mut(&mut self, index: Idx) -> &mut Self::Output {
		&mut self.as_mut_bitslice()[index]
	}
}

impl<A, O> Not for BitArray<A, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	type Output = Self;

	#[inline]
	fn not(mut self) -> Self::Output {
		for elem in self.as_raw_mut_slice() {
			elem.store_value(!elem.load_value());
		}
		self
	}
}

/// `BitArray` op-assigns: with another bit-array of its type, a memory element
/// at a time - the two have the same elements, all of them whole - and with
/// anything else a bit-slice takes, through the bit-slice.
macro_rules! bitop_assign {
	($($OpAssign:ident $op_assign:ident: |$a:ident, $b:ident| $op:expr);+ $(;)?) => { $(
		impl<A, O> $OpAssign<&BitArray<A, O>> for BitArray<A, O>
		where
			A: BitViewSized,
			O: BitOrder,
		{
			#[inline]
			fn $op_assign(&mut self, rhs: &Self) {
				for (elem, other) in
					self.as_raw_mut_slice().iter_mut().zip(rhs.as_raw_slice())
				{
					let ($a, $b) = (elem.load_value(), other.load_value());
					elem.store_value($op);
				}
			}
		}

		impl<A, O> $OpAssign<BitArray<A, O>> for BitArray<A, O>
		where
			A: BitViewSized,
			O: BitOrder,
		{
			#[inline]
			fn $op_assign(&mut self, rhs: Self) {
				self.$op_assign(&rhs);
			}
		}

		impl<A, O, T, O2> $OpAssign<&BitSlice<T, O2>> for BitArray<A, O>
		where
			A: BitViewSized,
			O: BitOrder,
			T: BitStore,
			O2: BitOrder,
		{
			#[inline]
			fn $op_assign(&mut self, rhs: &BitSlice<T, O2>) {
				self.as_mut_bitslice().$op_assign(rhs);
			}
		}

		#[cfg(feature = "alloc")]
		impl<A, O> $OpAssign<BitVec<A::Store, O>> for BitArray<A, O>
		where
			A: BitViewSized,
			O: BitOrder,
		{
			#[inline]
			fn $op_assign(&mut self, rhs: BitVec<A::Store, O>) {
				self.as_mut_bitslice().$op_assign(rhs.as_bitslice());
			}
		}

		#[cfg(feature = "alloc")]
		impl<A, O> $OpAssign<&BitVec<A::Store, O>> for BitArray<A, O>
		where
			A: BitViewSized,
			O: BitOrder,
		{
			#[inline]
			fn $op_assign(&mut self, rhs: &BitVec<A::Store, O>) {
				self.as_mut_bitslice().$op_assign(rhs.as_bitslice());
			}
		}

		#[cfg(feature = "alloc")]
		impl<A, O> $OpAssign<BitBox<A::Store, O>> for BitArray<A, O>
		where
			A: BitViewSized,
			O: BitOrder,
		{
			#[inline]
			fn $op_assign(&mut self, rhs: BitBox<A::Store, O>) {
				self.as_mut_bitslice().$op_assign(rhs.as_bitslice());
			}
		}

		#[cfg(feature = "alloc")]
		impl<A, O> $OpAssign<&BitBox<A::Store, O>> for BitArray<A, O>
		where
			A: BitViewSized,
			O: BitOrder,
		{
			#[inline]
			fn $op_assign(&mut self, rhs: &BitBox<A::Store, O>) {
				self.as_mut_bitslice().$op_assign(rhs.as_bitslice());
			}
		}
	)+ };
}

bitop_assign! {
	BitAndAssign bitand_assign: |a, b| a & b;
	BitOrAssign bitor_assign: |a, b| a | b;
	BitXorAssign bitxor_assign: |a, b| a ^ b;
}
