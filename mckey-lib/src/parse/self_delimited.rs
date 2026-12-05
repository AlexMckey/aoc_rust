//! Marker: [`Parse`](super::Parse) for `A` stops on its own, without a
//! following template literal.
//!
//! `#[format]` uses this (via a hardcoded name list + `#[delimited]`) to decide
//! whether `{a}{b}` is legal. A `Parse` impl is not enough — `bool`, `Word`,
//! `Line`, `Rest`, grids, collections, and derived word-matching enums need a
//! boundary.
//!
//! Self-delimited does **not** mean adjacent fields are unambiguous when their
//! lexical languages overlap. `{a}{b}` for two `i32`s compiles, but `"12"` is
//! consumed entirely by the first field. Derivation warns for known adjacent
//! numeric pairs. `{dir}{count}` is not warned.

/// Compile-time marker: this type's parser stops without a following literal.
pub trait SelfDelimited {}

macro_rules! impl_self_delimited {
    ($($t:ty),* $(,)?) => {$(
        impl SelfDelimited for $t {}
    )*};
}

impl_self_delimited!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64, char,
);

impl SelfDelimited for super::Digits {}
impl SelfDelimited for super::Bits {}
impl SelfDelimited for crate::geometry::Dir {}
impl SelfDelimited for crate::geometry::Pos {}
