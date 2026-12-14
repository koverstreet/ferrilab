use rand::random;

use crate::{
	prelude::*,
	slice::BitSliceIndex,
};

#[test]
fn bitand() {
	let a = random::<[u32; 3]>();
	let b = random::<[u32; 3]>();
	let c = [a[0] & b[0], a[1] & b[1], a[2] & b[2]];

	let mut d = a;
	*d.view_bits_mut::<Lsb0>() &= b.view_bits::<Lsb0>();
	assert_eq!(c, d);

	d = a;
	*d.view_bits_mut::<Msb0>() &= b.view_bits::<Msb0>();
	assert_eq!(c, d);

	let d = random::<[u8; 6]>();
	let e = random::<[u16; 3]>();

	let mut f = d;
	*f.view_bits_mut::<Lsb0>() &= e.view_bits::<Msb0>();
	for ((d, e), f) in (d
		.view_bits::<Lsb0>()
		.iter()
		.by_vals()
		.zip(e.view_bits::<Msb0>().iter().by_vals()))
	.zip(f.view_bits::<Lsb0>())
	{
		assert_eq!(d & e, f);
	}
}

#[test]
fn bitor() {
	let a = random::<[u32; 3]>();
	let b = random::<[u32; 3]>();
	let c = [a[0] | b[0], a[1] | b[1], a[2] | b[2]];

	let mut d = a;
	*d.view_bits_mut::<Lsb0>() |= b.view_bits::<Lsb0>();
	assert_eq!(c, d);

	d = a;
	*d.view_bits_mut::<Msb0>() |= b.view_bits::<Msb0>();
	assert_eq!(c, d);

	let d = random::<[u8; 6]>();
	let e = random::<[u16; 3]>();

	let mut f = d;
	*f.view_bits_mut::<Lsb0>() |= e.view_bits::<Msb0>();
	for ((d, e), f) in (d
		.view_bits::<Lsb0>()
		.iter()
		.by_vals()
		.zip(e.view_bits::<Msb0>().iter().by_vals()))
	.zip(f.view_bits::<Lsb0>())
	{
		assert_eq!(d | e, f);
	}
}

#[test]
fn bitxor() {
	let a = random::<[u32; 3]>();
	let b = random::<[u32; 3]>();
	let c = [a[0] ^ b[0], a[1] ^ b[1], a[2] ^ b[2]];

	let mut d = a;
	*d.view_bits_mut::<Lsb0>() ^= b.view_bits::<Lsb0>();
	assert_eq!(c, d);

	d = a;
	*d.view_bits_mut::<Msb0>() ^= b.view_bits::<Msb0>();
	assert_eq!(c, d);

	let d = random::<[u8; 6]>();
	let e = random::<[u16; 3]>();

	let mut f = d;
	*f.view_bits_mut::<Lsb0>() ^= e.view_bits::<Msb0>();
	for ((d, e), f) in (d
		.view_bits::<Lsb0>()
		.iter()
		.by_vals()
		.zip(e.view_bits::<Msb0>().iter().by_vals()))
	.zip(f.view_bits::<Lsb0>())
	{
		assert_eq!(d ^ e, f);
	}
}

#[test]
fn bit_not() {
	let a = random::<[u32; 3]>();
	let mut b = a;
	let _ = !b.view_bits_mut::<Msb0>();
	assert_eq!([!a[0], !a[1], !a[2]], b);

	let mut c = [0u32; 3];
	let d = !&mut c.view_bits_mut::<Lsb0>()[16 .. 80];
	let _ = !&mut d[24 .. 40];
	assert_eq!(c, [0xFF_FF_00_00, 0xFF_00_00_FF, 0x00_00_FF_FF]);
}

#[test]
fn indexing() {
	let bits = bits![mut 0, 1, 0, 0, 1];

	assert!(bits[1]);
	assert!(!bits[2]);
	assert_eq!(bits[1 ..= 2], bits![1, 0]);

	assert!((10 .. 12).get(bits).is_none());
	assert!((10 .. 12).get_mut(bits).is_none());
}

#[test]
#[should_panic = "index 10 out of bounds: 5"]
fn index_mut_usize() {
	let bits = bits![mut 0, 1, 0, 0, 1];
	10.index_mut(bits);
}

/// Every head offset on both sides, lengths across element boundaries and a
/// shorter right side: the word-at-a-time paths against a bit at a time.
macro_rules! bitop_exhaustive {
	($($name:ident: $t:ty, $o:ty);+ $(;)?) => { $(
		#[test]
		fn $name() {
			let bits = <$t>::BITS as usize;
			for _ in 0 .. 4 {
				let (a, b) = (random::<[$t; 4]>(), random::<[$t; 4]>());
				for ah in 0 .. bits {
					for bh in 0 .. bits {
						for len in [0, 1, bits - 1, bits, bits + 1, 2 * bits + 3] {
							for blen in [len, len.saturating_sub(3)] {
								let ops: [(fn(bool, bool) -> bool, u8); 3] =
									[(|x, y| x & y, 0), (|x, y| x | y, 1), (|x, y| x ^ y, 2)];
								for (f, which) in ops {
									let mut got = a;
									let mut want = a;
									let this = &mut got.view_bits_mut::<$o>()[ah .. ah + len];
									let that = &b.view_bits::<$o>()[bh .. bh + blen];
									match which {
										0 => *this &= that,
										1 => *this |= that,
										_ => *this ^= that,
									}
									let wv = want.view_bits_mut::<$o>();
									for i in 0 .. len {
										let y = i < blen && that[i];
										let x = wv[ah + i];
										wv.set(ah + i, f(x, y));
									}
									assert_eq!(got, want, "ah {} bh {} len {} blen {} op {}",
										ah, bh, len, blen, which);
								}
							}
						}
					}
				}
			}
		}
	)+ };
}

bitop_exhaustive! {
	bitop_u8_lsb0: u8, Lsb0;
	bitop_u8_msb0: u8, Msb0;
	bitop_u16_lsb0: u16, Lsb0;
	bitop_u32_lsb0: u32, Lsb0;
	bitop_u32_msb0: u32, Msb0;
	bitop_u64_lsb0: u64, Lsb0;
}

#[test]
fn bitarray_bitops() {
	let (a, b) = (random::<[u32; 2]>(), random::<[u32; 2]>());
	let (x, y) = (BitArray::<_, Lsb0>::new(a), BitArray::<_, Lsb0>::new(b));
	assert_eq!((x | y).into_inner(), [a[0] | b[0], a[1] | b[1]]);
	assert_eq!((x & y).into_inner(), [a[0] & b[0], a[1] & b[1]]);
	assert_eq!((x ^ &y).into_inner(), [a[0] ^ b[0], a[1] ^ b[1]]);

	let mut z = x;
	z |= y.as_bitslice();
	assert_eq!(z.into_inner(), [a[0] | b[0], a[1] | b[1]]);
}

/// Equality and swap, every head offset on both sides, against a bit at a
/// time.
macro_rules! eq_swap_exhaustive {
	($($name:ident: $t:ty, $o:ty);+ $(;)?) => { $(
		#[test]
		fn $name() {
			let bits = <$t>::BITS as usize;
			for _ in 0 .. 4 {
				let (a, b) = (random::<[$t; 4]>(), random::<[$t; 4]>());
				for ah in 0 .. bits {
					for bh in 0 .. bits {
						for len in [0, 1, bits - 1, bits, bits + 1, 2 * bits + 3] {
							let x = &a.view_bits::<$o>()[ah .. ah + len];
							let y = &b.view_bits::<$o>()[bh .. bh + len];
							assert_eq!(x == y, x.iter().by_vals().eq(y.iter().by_vals()));

							let mut c = a;
							c.view_bits_mut::<$o>()[bh .. bh + len]
								.copy_from_bitslice(&a.view_bits::<$o>()[ah .. ah + len]);
							assert!(c.view_bits::<$o>()[bh .. bh + len] == a.view_bits::<$o>()[ah .. ah + len]);

							let (mut p, mut q) = (a, b);
							p.view_bits_mut::<$o>()[ah .. ah + len]
								.swap_with_bitslice(&mut q.view_bits_mut::<$o>()[bh .. bh + len]);
							assert!(p.view_bits::<$o>()[ah .. ah + len] == b.view_bits::<$o>()[bh .. bh + len]);
							assert!(q.view_bits::<$o>()[bh .. bh + len] == a.view_bits::<$o>()[ah .. ah + len]);
							assert_eq!(p.view_bits::<$o>()[.. ah], a.view_bits::<$o>()[.. ah]);
						}
					}
				}
			}
		}
	)+ };
}

eq_swap_exhaustive! {
	eq_swap_u8_lsb0: u8, Lsb0;
	eq_swap_u8_msb0: u8, Msb0;
	eq_swap_u32_lsb0: u32, Lsb0;
	eq_swap_u64_lsb0: u64, Lsb0;
}
