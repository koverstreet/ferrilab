//! pin-init's `Zeroable` for bit-arrays.
//!
//! A bit-array whose storage is all zeroes is valid, and empty - for the
//! storage types `bitvec` itself provides, which are integers, and cells and
//! atomics of them. `BitStore` is not sealed, so the impls are per storage
//! type, not for any `BitStore`: another crate's might not be.

use core::cell::Cell;

use super::BitArray;
use crate::order::BitOrder;

macro_rules! zeroable {
	($($store:ty),+ $(,)?) => { $(
		// SAFETY: the storage is integers, of which zero is one
		unsafe impl<O> pin_init::Zeroable for BitArray<$store, O>
		where O: BitOrder {}

		// SAFETY: as above, an element at a time
		unsafe impl<O, const N: usize> pin_init::Zeroable for BitArray<[$store; N], O>
		where O: BitOrder {}
	)+ };
}

zeroable!(u8, u16, u32, u64, usize);
zeroable!(Cell<u8>, Cell<u16>, Cell<u32>, Cell<u64>, Cell<usize>);

#[cfg(target_has_atomic = "8")]
zeroable!(core::sync::atomic::AtomicU8);
#[cfg(target_has_atomic = "16")]
zeroable!(core::sync::atomic::AtomicU16);
#[cfg(target_has_atomic = "32")]
zeroable!(core::sync::atomic::AtomicU32);
#[cfg(all(target_pointer_width = "64", target_has_atomic = "64"))]
zeroable!(core::sync::atomic::AtomicU64);
#[cfg(target_has_atomic = "ptr")]
zeroable!(core::sync::atomic::AtomicUsize);

#[cfg(test)]
mod tests {
	use core::sync::atomic::AtomicUsize;

	use static_assertions::*;

	use crate::prelude::*;

	#[test]
	fn zeroable_impl() {
		assert_impl_all!(BitArray<[u16; 1], Lsb0>: pin_init::Zeroable);
		assert_impl_all!(BitArray<usize, Lsb0>: pin_init::Zeroable);
		assert_impl_all!(BitArray<[AtomicUsize; 4], Lsb0>: pin_init::Zeroable);
	}
}
