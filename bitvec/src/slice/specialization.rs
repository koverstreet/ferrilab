#![doc = include_str!("../../doc/slice/specialization.md")]

use core::{
	iter,
	ops::Range,
};

use funty::Integral;

use super::BitSlice;
use crate::{
	devel as dvl,
	domain::Domain,
	field::BitField,
	index::{
		BitEnd,
		BitIdx,
	},
	mem,
	order::{
		BitOrder,
		Lsb0,
		Msb0,
	},
	store::BitStore,
};

mod lsb0;
mod msb0;

/// Processor width, used for chunking.
const WORD_BITS: usize = mem::bits_of::<usize>();

/// Tests whether the masked portion of an integer has a `0` bit in it.
fn has_zero<T>(val: T, mask: T) -> bool
where T: Integral {
	val | !mask != !T::ZERO
}

impl<T, O> BitSlice<T, O>
where
	T: BitStore,
	O: BitOrder,
{
	/// Forces the storage type parameter to be its accessor type.
	///
	/// Functions must use this when working with maybe-overlapping regions
	/// within a single bit-slice, as the accessor is always tolerant of
	/// aliasing.
	#[inline]
	fn as_accessor(&mut self) -> &BitSlice<T::Access, O> {
		unsafe { &*(self as *const Self as *const BitSlice<T::Access, O>) }
	}

	/// Attempts to change a bit-slice reference to caller-supplied type
	/// parameters.
	///
	/// If `<T, O>` is identical to `<T2, O2>`, this returns `Some` with the
	/// bit-slice reference unchanged in value but changed in type. If the types
	/// differ, it returns `None`. This is useful for creating statically-known
	/// bit-slice types within generic contexts.
	pub(crate) fn coerce<T2, O2>(&self) -> Option<&BitSlice<T2, O2>>
	where
		T2: BitStore,
		O2: BitOrder,
	{
		if dvl::match_types::<T, O, T2, O2>() {
			Some(unsafe { &*(self as *const Self as *const BitSlice<T2, O2>) })
		}
		else {
			None
		}
	}

	/// See [`.coerce()`].
	///
	/// [`.coerce()`]: Self::coerce
	pub(crate) fn coerce_mut<T2, O2>(&mut self) -> Option<&mut BitSlice<T2, O2>>
	where
		T2: BitStore,
		O2: BitOrder,
	{
		if dvl::match_types::<T, O, T2, O2>() {
			Some(unsafe { &mut *(self as *mut Self as *mut BitSlice<T2, O2>) })
		}
		else {
			None
		}
	}
}

impl<T, O> BitSlice<T, O>
where
	T: BitStore,
	O: BitOrder,
{
	/// Applies a Boolean-arithmetic function across all the bits in a pair,
	/// a memory element at a time. The secondary bit-slice is zero-extended if
	/// it expires before `self` does.
	///
	/// Where the two start at the same bit of an element - a bit-array and
	/// its kin always do - their domains have the same shape, and each element
	/// is one operation, the partial ones under their masks. Where they don't,
	/// `that` is loaded an element's width at a time against `self`'s
	/// elements.
	#[inline]
	pub(crate) fn sp_bitop_assign(
		&mut self,
		that: &Self,
		op: impl Fn(T::Mem, T::Mem) -> T::Mem,
	) {
		let n = self.len().min(that.len());
		let this = &mut self[.. n];
		let that = &that[.. n];

		if this.as_bitspan().head() == that.as_bitspan().head() {
			bitop_same_domain(this, that, &op);
		}
		else {
			this.sp_bitop_shifted(that, &op);
		}

		if n < self.len() {
			map_domain(&mut self[n ..], |v| op(v, <T::Mem as Integral>::ZERO));
		}
	}

	/// `sp_bitop_assign()` where the two start at different bits of their
	/// elements. Out of line, so the common case inlines alone.
	#[inline(never)]
	fn sp_bitop_shifted(&mut self, that: &Self, op: &impl Fn(T::Mem, T::Mem) -> T::Mem) {
		if let (Some(this), Some(that)) =
			(self.coerce_mut::<T, Lsb0>(), that.coerce::<T, Lsb0>())
		{
			bitop_shifted(this, that, op, Endian::Little);
		}
		else if let (Some(this), Some(that)) =
			(self.coerce_mut::<T, Msb0>(), that.coerce::<T, Msb0>())
		{
			bitop_shifted(this, that, op, Endian::Big);
		}
		else {
			let (zero, one) = (<T::Mem as Integral>::ZERO, <T::Mem as Integral>::ONE);
			let bit = |b: bool| if b { one } else { zero };
			for (a, b) in self.as_mut_bitptr_range().zip(that.as_bitptr_range()) {
				unsafe {
					a.write(op(bit(a.read()), bit(b.read())) != zero);
				}
			}
		}
	}
}

/// `this op= that`, for two bit-slices whose domains have the same shape.
fn bitop_same_domain<T, O>(
	this: &mut BitSlice<T, O>,
	that: &BitSlice<T, O>,
	op: &impl Fn(T::Mem, T::Mem) -> T::Mem,
) where
	T: BitStore,
	O: BitOrder,
{
	match (this.domain_mut(), that.domain()) {
		(Domain::Enclave(mut a), Domain::Enclave(b)) => {
			a.store_value(op(a.load_value(), b.load_value()));
		},
		(
			Domain::Region { head: ah, body: ab, tail: at },
			Domain::Region { head: bh, body: bb, tail: bt },
		) => {
			if let (Some(mut a), Some(b)) = (ah, bh) {
				a.store_value(op(a.load_value(), b.load_value()));
			}
			for (a, b) in ab.iter_mut().zip(bb) {
				a.store_value(op(a.load_value(), b.load_value()));
			}
			if let (Some(mut a), Some(b)) = (at, bt) {
				a.store_value(op(a.load_value(), b.load_value()));
			}
		},
		_ => unreachable!("the same head and length make the same domain"),
	}
}

/// The load and store an ordering's elements read whole with.
#[derive(Clone, Copy)]
enum Endian {
	Little,
	Big,
}

/// `this op= that` where `that` starts at a different bit of its element: a
/// piece per element of `this`, `that` loaded across the two of its own each
/// one spans.
fn bitop_shifted<T, O>(
	this: &mut BitSlice<T, O>,
	that: &BitSlice<T, O>,
	op: &impl Fn(T::Mem, T::Mem) -> T::Mem,
	endian: Endian,
) where
	T: BitStore,
	O: BitOrder,
	BitSlice<T, O>: BitField,
{
	let load = |s: &BitSlice<T, O>| match endian {
		Endian::Little => s.load_le::<T::Mem>(),
		Endian::Big => s.load_be::<T::Mem>(),
	};
	for r in element_pieces(this) {
		let v = op(load(&this[r.clone()]), load(&that[r.clone()]));
		let piece = &mut this[r];
		match endian {
			Endian::Little => piece.store_le(v),
			Endian::Big => piece.store_be(v),
		}
	}
}

/// Each element under `bits` replaced by `f` of it, the partial ones under
/// their masks.
fn map_domain<T, O>(bits: &mut BitSlice<T, O>, f: impl Fn(T::Mem) -> T::Mem)
where
	T: BitStore,
	O: BitOrder,
{
	match bits.domain_mut() {
		Domain::Enclave(mut e) => {
			e.store_value(f(e.load_value()));
		},
		Domain::Region { head, body, tail } => {
			if let Some(mut e) = head {
				e.store_value(f(e.load_value()));
			}
			for e in body {
				e.store_value(f(e.load_value()));
			}
			if let Some(mut e) = tail {
				e.store_value(f(e.load_value()));
			}
		},
	}
}

impl<T, O> BitSlice<T, O>
where
	T: BitStore,
	O: BitOrder,
{
	/// Tests two bit-slices for equality, a memory element at a time: the
	/// elements themselves where both start at the same bit of one, as
	/// `sp_bitop_assign` has it.
	#[inline]
	pub(crate) fn sp_eq(&self, that: &Self) -> bool {
		if self.len() != that.len() {
			return false;
		}

		if self.as_bitspan().head() != that.as_bitspan().head() {
			return self.sp_eq_shifted(that);
		}

		match (self.domain(), that.domain()) {
			(Domain::Enclave(a), Domain::Enclave(b)) => {
				a.load_value() == b.load_value()
			},
			(
				Domain::Region { head: ah, body: ab, tail: at },
				Domain::Region { head: bh, body: bb, tail: bt },
			) => {
				ah.map(|e| e.load_value()) == bh.map(|e| e.load_value())
					&& ab.iter().map(BitStore::load_value)
						.eq(bb.iter().map(BitStore::load_value))
					&& at.map(|e| e.load_value()) == bt.map(|e| e.load_value())
			},
			_ => unreachable!("the same head and length make the same domain"),
		}
	}

	/// `sp_eq()` where the two start at different bits of their elements:
	/// each element of one against the bits of the other it spans. Out of
	/// line, so the common case inlines alone.
	#[inline(never)]
	fn sp_eq_shifted(&self, that: &Self) -> bool {
		if let (Some(this), Some(that)) =
			(self.coerce::<T, Lsb0>(), that.coerce::<T, Lsb0>())
		{
			element_pieces(this).all(|r| {
				this[r.clone()].load_le::<T::Mem>() == that[r].load_le::<T::Mem>()
			})
		}
		else if let (Some(this), Some(that)) =
			(self.coerce::<T, Msb0>(), that.coerce::<T, Msb0>())
		{
			element_pieces(this).all(|r| {
				this[r.clone()].load_be::<T::Mem>() == that[r].load_be::<T::Mem>()
			})
		}
		else {
			self.iter().by_vals().eq(that.iter().by_vals())
		}
	}
}

/// The ranges of `bits` that each lie in one of its elements: to the end of
/// the head's, then an element's width at a time.
fn element_pieces<T, O>(bits: &BitSlice<T, O>) -> impl Iterator<Item = Range<usize>>
where
	T: BitStore,
	O: BitOrder,
{
	let width = mem::bits_of::<T::Mem>();
	let len = bits.len();
	let first = (width - bits.as_bitspan().head().into_inner() as usize).min(len);
	iter::successors(Some(0 .. first), move |r| {
		(r.end < len).then(|| r.end .. (r.end + width).min(len))
	})
	.filter(|r| !r.is_empty())
}

impl<T, O> BitSlice<T, O>
where
	T: BitStore,
	O: BitOrder,
{
	/// Swaps two bit-slices of the same length that start at the same bit of
	/// an element: their domains have the same shape, so a memory element at
	/// a time, the partial ones under their masks.
	pub(crate) fn sp_swap_same_domain(&mut self, that: &mut Self) {
		match (self.domain_mut(), that.domain_mut()) {
			(Domain::Enclave(mut a), Domain::Enclave(mut b)) => {
				let v = a.load_value();
				a.store_value(b.load_value());
				b.store_value(v);
			},
			(
				Domain::Region { head: ah, body: ab, tail: at },
				Domain::Region { head: bh, body: bb, tail: bt },
			) => {
				if let (Some(mut a), Some(mut b)) = (ah, bh) {
					let v = a.load_value();
					a.store_value(b.load_value());
					b.store_value(v);
				}
				for (a, b) in ab.iter_mut().zip(bb.iter_mut()) {
					let v = a.load_value();
					a.store_value(b.load_value());
					b.store_value(v);
				}
				if let (Some(mut a), Some(mut b)) = (at, bt) {
					let v = a.load_value();
					a.store_value(b.load_value());
					b.store_value(v);
				}
			},
			_ => unreachable!("the same head and length make the same domain"),
		}
	}
}

impl<T, O> BitSlice<T, O>
where
	T: BitStore,
	O: BitOrder,
{
	/// The first element under a non-empty `self`: its value masked to the
	/// bits of `self` in it, the index within it of the first of them, and how
	/// many there are.
	#[inline]
	pub(crate) fn sp_front_elem(&self) -> (T::Mem, u8, usize) {
		let span = self.as_bitspan();
		let head = span.head();
		let n = (mem::bits_of::<T::Mem>() - head.into_inner() as usize)
			.min(self.len());
		let end = unsafe { BitEnd::new_unchecked(head.into_inner() + n as u8) };
		let elem = unsafe { &*span.address().to_const() }.load_value();
		(elem & O::mask(head, end).into_inner(), head.into_inner(), n)
	}

	/// `first_one_from()` in an ordering whose bit numbers are counts of
	/// zeros: `skip` shifts an element past its first `off` bits, and `first`
	/// counts to the first set bit left. A set bit past the end comes after
	/// every one before it, so the end bounds the answer and needs no mask.
	#[inline]
	pub(crate) fn sp_first_one_from(
		&self,
		from: usize,
		skip: impl Fn(T::Mem, u32) -> T::Mem,
		first: impl Fn(T::Mem) -> u32,
	) -> Option<usize> {
		let span = self.as_bitspan();
		let bits = mem::bits_of::<T::Mem>();
		let head = span.head().into_inner() as usize;
		let end = head + self.len();
		let mut pos = head + from;
		while pos < end {
			let elem = unsafe { &*span.address().add(pos / bits).to_const() };
			let v = skip(elem.load_value(), (pos % bits) as u32);
			if v != <T::Mem as Integral>::ZERO {
				let i = pos + first(v) as usize;
				return (i < end).then(|| i - head);
			}
			pos = (pos / bits + 1) * bits;
		}
		None
	}

	/// The last element under a non-empty `self`, as `sp_front_elem()` has the
	/// first.
	#[inline]
	pub(crate) fn sp_back_elem(&self) -> (T::Mem, u8, usize) {
		let span = self.as_bitspan();
		let tail = span.tail();
		let n = (tail.into_inner() as usize).min(self.len());
		let start = tail.into_inner() - n as u8;
		let addr = unsafe { span.address().add(span.elements() - 1) };
		let elem = unsafe { &*addr.to_const() }.load_value();
		let mask = O::mask(unsafe { BitIdx::new_unchecked(start) }, tail);
		(elem & mask.into_inner(), start, n)
	}
}
