#![doc = include_str!("../doc/array.md")]

use core::marker::PhantomData;

use funty::Integral;

use crate::{
	mem,
	order::{
		BitOrder,
		Lsb0,
	},
	slice::BitSlice,
	store::BitStore,
	view::{
		BitView,
		BitViewSized,
	},
};

mod api;
mod const_ops;
mod iter;
mod ops;
mod tests;
mod traits;
#[cfg(feature = "pin-init")]
mod zeroable;

pub use self::iter::{
	IntoIter,
	IterOnes,
	Ones,
};

#[repr(transparent)]
#[doc = include_str!("../doc/array/BitArray.md")]
#[cfg_attr(feature = "zerocopy", derive(
	zerocopy_derive::FromBytes,
	zerocopy_derive::IntoBytes,
	zerocopy_derive::Immutable,
	zerocopy_derive::KnownLayout,
))]
pub struct BitArray<A = [usize; 1], O = Lsb0>
where
	A: BitViewSized,
	O: BitOrder,
{
	/// The ordering of bits within an `A::Store` element.
	pub _ord: PhantomData<O>,
	/// The wrapped data buffer.
	pub data: A,
}

impl<A, O> BitArray<A, O>
where
	A: BitViewSized,
	O: BitOrder,
{
	/// A bit-array with all bits initialized to zero.
	pub const ZERO: Self = Self {
		_ord: PhantomData,
		data: A::ZERO,
	};

	/// Wraps an existing buffer as a bit-array.
	///
	/// ## Examples
	///
	/// ```rust
	/// use bitvec::prelude::*;
	///
	/// let data = [0u16, 1, 2, 3];
	/// let bits = BitArray::<_, Msb0>::new(data);
	/// assert_eq!(bits.len(), 64);
	/// ```
	#[inline]
	pub const fn new(data: A) -> Self {
		Self {
			_ord: PhantomData,
			data,
		}
	}

	/// Removes the bit-array wrapper, returning the contained buffer.
	///
	/// ## Examples
	///
	/// ```rust
	/// use bitvec::prelude::*;
	///
	/// let bits = bitarr![0; 30];
	/// let native: [usize; 1] = bits.into_inner();
	/// ```
	#[inline]
	pub fn into_inner(self) -> A {
		self.data
	}

	/// Explicitly views the bit-array as a bit-slice.
	#[inline]
	pub fn as_bitslice(&self) -> &BitSlice<A::Store, O> {
		self.data.view_bits::<O>()
	}

	/// Explicitly views the bit-array as a mutable bit-slice.
	#[inline]
	pub fn as_mut_bitslice(&mut self) -> &mut BitSlice<A::Store, O> {
		self.data.view_bits_mut::<O>()
	}

	/// Views the bit-array as a slice of its underlying memory elements.
	#[inline]
	pub fn as_raw_slice(&self) -> &[A::Store] {
		self.data.as_raw_slice()
	}

	/// Views the bit-array as a mutable slice of its underlying memory
	/// elements.
	#[inline]
	pub fn as_raw_mut_slice(&mut self) -> &mut [A::Store] {
		self.data.as_raw_mut_slice()
	}

	/// Gets the length (in bits) of the bit-array.
	///
	/// This method is a compile-time constant.
	#[inline]
	pub fn len(&self) -> usize {
		mem::bits_of::<A>()
	}

	/// Tests whether the array is empty.
	///
	/// This method is a compile-time constant.
	#[inline]
	pub fn is_empty(&self) -> bool {
		mem::bits_of::<A>() == 0
	}

	/// Tests whether any bit is set: the bit-slice's [`.any()`], a memory
	/// element at a time - a bit-array's elements are all whole.
	///
	/// [`.any()`]: crate::slice::BitSlice::any
	#[inline]
	pub fn any(&self) -> bool {
		self.as_raw_slice()
			.iter()
			.any(|e| e.load_value() != <Mem<A> as Integral>::ZERO)
	}

	/// Tests whether every bit is set, as [`.any()`] does.
	///
	/// [`.any()`]: Self::any
	#[inline]
	pub fn all(&self) -> bool {
		self.as_raw_slice()
			.iter()
			.all(|e| e.load_value() == !<Mem<A> as Integral>::ZERO)
	}

	/// Tests whether no bit is set, as [`.any()`] does.
	///
	/// [`.any()`]: Self::any
	#[inline]
	pub fn not_any(&self) -> bool {
		!self.any()
	}

	/// Tests whether some bit is clear, as [`.any()`] does.
	///
	/// [`.any()`]: Self::any
	#[inline]
	pub fn not_all(&self) -> bool {
		!self.all()
	}
}

impl<T, O, const N: usize> BitArray<[T; N], O>
where
	T: BitStore,
	O: BitOrder,
{
	/// Its elements' values, as a bit-array of plain integers: what one whose
	/// elements are atomic holds now, loaded an element at a time.
	///
	/// ## Examples
	///
	/// ```rust
	/// use bitvec::prelude::*;
	/// use core::sync::atomic::AtomicU8;
	///
	/// let bits = BitArray::<[AtomicU8; 2]>::new([AtomicU8::new(5), AtomicU8::new(1)]);
	/// assert_eq!(bits.load_values().into_inner(), [5u8, 1]);
	/// ```
	#[inline]
	pub fn load_values(&self) -> BitArray<[T::Mem; N], O> {
		BitArray::new(core::array::from_fn(|i| self.data[i].load_value()))
	}
}

/// A bit-array's memory element, as its integer.
type Mem<A> = <<A as BitView>::Store as BitStore>::Mem;
