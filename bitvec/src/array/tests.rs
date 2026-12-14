//! Unit tests for bit-arrays.

#![cfg(test)]

use core::{
	borrow::{
		Borrow,
		BorrowMut,
	},
	cell::Cell,
	convert::TryFrom,
	fmt::Debug,
	hash::Hash,
	ops::{
		BitAnd,
		BitOr,
		BitXor,
		Index,
		IndexMut,
		Range,
	},
};

use static_assertions::*;

use crate::prelude::*;

#[test]
fn core_impl() {
	assert_impl_all!(
		BitArray: AsMut<BitSlice>,
		AsRef<BitSlice>,
		Borrow<BitSlice>,
		BorrowMut<BitSlice>,
		Debug,
		Default,
		Eq,
		Hash,
		Index<usize>,
		Index<Range<usize>>,
		IndexMut<Range<usize>>,
		IntoIterator,
		Ord,
		PartialEq<&'static BitSlice>,
		PartialEq<&'static mut BitSlice>,
		PartialOrd<&'static BitSlice>,
		TryFrom<&'static BitSlice>,
	);
	assert_impl_all!(&'static BitArray: TryFrom<&'static BitSlice>);
	assert_impl_all!(&'static mut BitArray: TryFrom<&'static mut BitSlice>);
}

#[test]
fn bonus_impl() {
	assert_impl_all!(
		BitArray: BitAnd<&'static BitSlice>,
		BitAnd<BitArray>,
		BitOr<&'static BitSlice>,
		BitOr<BitArray>,
		BitXor<&'static BitSlice>,
		BitXor<BitArray>,
	);
}

#[test]
fn make_and_view() {
	let data = [1u8, 2, 3, 4];
	let bits = BitArray::<_, Msb0>::new(data);

	assert_eq!(bits.as_bitslice(), data.view_bits::<Msb0>());

	assert_eq!(bits.len(), data.view_bits::<Msb0>().len());
	assert!(!bits.is_empty());
	assert_eq!(bits.into_inner(), data);
}

#[test]
fn ops() {
	let a = bitarr![0, 0, 1, 1];
	let b = bitarr![0, 1, 0, 1];

	let c = a & b;
	assert_eq!(c, bitarr![0, 0, 0, 1]);

	let d = a | b;
	assert_eq!(d, bitarr![0, 1, 1, 1]);

	let e = a ^ b;
	assert_eq!(e, bitarr![0, 1, 1, 0]);

	let mut f = !e;
	assert_eq!(f[.. 4], bitarr![1, 0, 0, 1][.. 4]);

	let _: &BitSlice = &a;
	let _: &mut BitSlice = &mut f;
}

#[test]
fn traits() {
	let a = BitArray::<[Cell<u16>; 3], Msb0>::default();
	let b = a.clone();
	assert_eq!(a, b);

	let mut c = rand::random::<[u8; 4]>();
	let d = c.view_bits_mut::<Lsb0>();
	assert!(<&BitArray<[u8; 4], Lsb0>>::try_from(&*d).is_ok());
	assert!(<&mut BitArray<[u8; 4], Lsb0>>::try_from(&mut *d).is_ok());
	assert!(<&BitArray<[u8; 3], Lsb0>>::try_from(&d[4 .. 28]).is_err());
	assert!(<&mut BitArray<[u8; 3], Lsb0>>::try_from(&mut d[4 .. 28]).is_err());
	assert_eq!(BitArray::<[u8; 4], Lsb0>::try_from(&*d).unwrap(), *d);
}

#[test]
fn iter() {
	let data = rand::random::<[u32; 4]>();
	let bits = data.into_bitarray::<Lsb0>();
	let view = data.view_bits::<Lsb0>();

	assert!(bits
		.into_iter()
		.zip(view.iter().by_vals())
		.all(|(a, b)| a == b));

	let mut iter = bits.into_iter();
	assert!(iter.next().is_some());
	assert!(iter.next_back().is_some());
	assert!(iter.nth(6).is_some());
	assert!(iter.nth_back(6).is_some());
	assert_eq!(iter.len(), 112);

	assert_eq!(iter.as_bitslice(), &view[8 .. 120]);
	assert_eq!(iter.as_mut_bitslice(), &view[8 .. 120]);
}

#[cfg(feature = "alloc")]
mod format {
	#[cfg(not(feature = "std"))]
	use alloc::format;
	use core::{
		any,
		convert::TryFrom,
	};

	use super::{
		BitArray,
		Lsb0,
	};

	#[test]
	fn render() {
		let render = format!("{:?}", BitArray::<u8, Lsb0>::ZERO);
		assert!(render.starts_with(&format!(
			"BitArray<u8, {}>",
			any::type_name::<Lsb0>(),
		)));
		assert!(render.ends_with("[0, 0, 0, 0, 0, 0, 0, 0]"));

		assert_eq!(
			format!(
				"{:?}",
				BitArray::<u8, Lsb0>::try_from(bits![u8, Lsb0; 0, 1])
					.unwrap_err(),
			),
			"TryFromBitSliceError::UnequalLen(2 != 8)",
		);
		assert_eq!(
			format!(
				"{:?}",
				BitArray::<u8, Lsb0>::try_from(&bits![u8, Lsb0; 0; 9][1 ..])
					.unwrap_err(),
			),
			"TryFromBitSliceError::Misaligned",
		);
	}
}

#[test]
#[cfg(feature = "zerocopy")]
fn zerocopy_impl() {
	use core::sync::atomic::AtomicUsize;

	assert_impl_all!(BitArray<[u16; 1], Lsb0>:
		zerocopy::FromZeros,
		zerocopy::FromBytes,
		zerocopy::IntoBytes,
		zerocopy::Immutable,
		zerocopy::KnownLayout,
	);
	assert_impl_all!(BitArray<[AtomicUsize; 2], Lsb0>:
		zerocopy::FromZeros,
		zerocopy::FromBytes,
		zerocopy::IntoBytes,
	);
	assert_not_impl_any!(BitArray<[AtomicUsize; 2], Lsb0>: zerocopy::Immutable);
}

#[test]
fn const_ops() {
	macro_rules! check {
		($t:ty, $o:ty) => {{
			const A: BitArray<[$t; 2], $o> = BitArray::<[$t; 2], $o>::ZERO.with(0).with(3).with(13);
			const B: BitArray<[$t; 2], $o> = BitArray::<[$t; 2], $o>::ZERO.with(3).with(9);

			let mut a = BitArray::<[$t; 2], $o>::ZERO;
			for i in [0, 3, 13] {
				a.set(i, true);
			}
			let mut b = BitArray::<[$t; 2], $o>::ZERO;
			for i in [3, 9] {
				b.set(i, true);
			}

			assert_eq!(A, a);
			assert_eq!(A.union(B), a | b);
			assert_eq!(A.intersection(B), a & b);
			assert_eq!(A.difference(B), a & !b);
			assert_eq!(A.count_ones(), a.count_ones());
			assert_eq!(A.without(3), {
				let mut c = a;
				c.set(3, false);
				c
			});
			for i in 0 .. 2 * <$t>::BITS as usize + 3 {
				assert_eq!(A.test(i), a.as_bitslice().test(i), "bit {}", i);
			}
		}};
	}

	check!(u8, Lsb0);
	check!(u8, Msb0);
	check!(u16, Lsb0);
	check!(u16, Msb0);
	check!(u32, Lsb0);
	check!(u32, Msb0);
	check!(usize, Lsb0);
	check!(usize, Msb0);
	#[cfg(target_pointer_width = "64")]
	{
		check!(u64, Lsb0);
		check!(u64, Msb0);
	}
}

/// A bit-array's own `iter_ones` from the front, the back and both
/// alternately, against the bit-slice's.
macro_rules! array_iter_ones {
	($($name:ident: $t:ty, $o:ty);+ $(;)?) => { $(
		#[test]
		fn $name() {
			fn check<const N: usize>() {
				for density in [0, 1, 3, 6] {
					let mut words = [0 as $t; N];
					for w in &mut words {
						*w = rand::random::<$t>();
						for _ in 0 .. density {
							*w &= rand::random::<$t>();
						}
					}
					let bits = BitArray::<[$t; N], $o>::new(words);
					let want = bits.as_bitslice().iter_ones().collect::<Vec<_>>();

					for b in [bits, !bits] {
						let s = b.as_bitslice();
						assert_eq!(b.any(), s.any());
						assert_eq!(b.all(), s.all());
						assert_eq!(b.not_any(), s.not_any());
						assert_eq!(b.not_all(), s.not_all());
						assert_eq!(b.first_one(), s.first_one());
						assert_eq!(b.last_one(), s.last_one());
					}
					let full = BitArray::<[$t; N], $o>::new([!0; N]);
					assert!(full.all() && !full.not_all() && full.any());

					assert_eq!(bits.iter_ones().collect::<Vec<_>>(), want);
					assert_eq!(bits.iter_ones().len(), want.len());

					let mut back = bits.iter_ones().rev().collect::<Vec<_>>();
					back.reverse();
					assert_eq!(back, want);

					let mut ones = bits.iter_ones();
					let (mut front, mut rear) = (Vec::new(), Vec::new());
					loop {
						match ones.next() {
							Some(i) => front.push(i),
							None => break,
						}
						match ones.next_back() {
							Some(i) => rear.push(i),
							None => break,
						}
					}
					assert_eq!(ones.next(), None);
					assert_eq!(ones.next_back(), None);
					rear.reverse();
					front.extend(rear);
					assert_eq!(front, want);
				}
			}
			for _ in 0 .. 16 {
				check::<1>();
				check::<2>();
				check::<3>();
			}
		}
	)+ };
}

array_iter_ones! {
	array_iter_ones_u8_lsb0: u8, Lsb0;
	array_iter_ones_u8_msb0: u8, Msb0;
	array_iter_ones_u16_lsb0: u16, Lsb0;
	array_iter_ones_u32_lsb0: u32, Lsb0;
	array_iter_ones_u32_msb0: u32, Msb0;
	array_iter_ones_u64_lsb0: u64, Lsb0;
	array_iter_ones_u64_msb0: u64, Msb0;
}
