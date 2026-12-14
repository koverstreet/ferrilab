#![doc = include_str!("../../doc/slice/specialization.md")]

use funty::Integral;

use super::BitSlice;
use crate::{
	devel as dvl,
	domain::Domain,
	field::BitField,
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

/// Tests whether the masked portion of an integer has a `1` bit in it.
fn has_one<T>(val: T, mask: T) -> bool
where T: Integral {
	val & mask != T::ZERO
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
		else if let (Some(this), Some(that)) =
			(this.coerce_mut::<T, Lsb0>(), that.coerce::<T, Lsb0>())
		{
			bitop_shifted(this, that, &op, Endian::Little);
		}
		else if let (Some(this), Some(that)) =
			(this.coerce_mut::<T, Msb0>(), that.coerce::<T, Msb0>())
		{
			bitop_shifted(this, that, &op, Endian::Big);
		}
		else {
			let (zero, one) = (<T::Mem as Integral>::ZERO, <T::Mem as Integral>::ONE);
			let bit = |b: bool| if b { one } else { zero };
			for (a, b) in this.as_mut_bitptr_range().zip(that.as_bitptr_range()) {
				unsafe {
					a.write(op(bit(a.read()), bit(b.read())) != zero);
				}
			}
		}

		map_domain(&mut self[n ..], |v| op(v, <T::Mem as Integral>::ZERO));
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
	let bits = mem::bits_of::<T::Mem>();
	let len = this.len();
	let mut start = 0;
	let mut end = (bits - this.as_bitspan().head().into_inner() as usize).min(len);
	while start < len {
		let v = op(load(&this[start .. end]), load(&that[start .. end]));
		let piece = &mut this[start .. end];
		match endian {
			Endian::Little => piece.store_le(v),
			Endian::Big => piece.store_be(v),
		}
		start = end;
		end = (end + bits).min(len);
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
