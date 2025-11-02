mod tests;
mod trait_impls;
mod type_aliases;

/// Run-time value.
///
/// Supports IntegralSize interface.
///
/// Supports addition, multiplicaiton, as well as (checked) division.
///
/// Supports all of these at const-time.
/// ```
/// # #![allow(incomplete_features)]
/// # #![feature(generic_const_exprs)]
/// # use composable_layouts::{C, D, IntegralSize};
/// let dyn_4 = D(4);
/// assert_eq!(dyn_4.size(), 4);
/// assert_eq!((dyn_4 + D(3)).size(), 7);
/// assert_eq!(dyn_4 / C::<2>, D(2)); // Math with constants works!
/// ```
/// ```should_panic
/// # #![allow(incomplete_features)]
/// # #![feature(generic_const_exprs)]
/// # use composable_layouts::{C, D, IntegralSize};
/// # let dyn_4 = D(4);
/// let dyn_3 = D(3);
/// let _ = dyn_4 / dyn_3; // panics!
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct D(pub usize);

/// Compile-time constant. Supports IntegralSize interface.
/// Supports addition, multiplication, as well as (checked) division.
/// Supports all of these at const-time.
/// ```
/// # #![allow(incomplete_features)]
/// # #![feature(generic_const_exprs)]
/// # use composable_layouts::{C,IntegralSize};
/// let len_10: C::<10> = C::<10>;
/// assert_eq!(len_10.size(), 10);
/// let len_12 /* type inference works! */ = len_10 + C::<2>;
/// assert_eq!(len_12.size(), 12);
/// assert_eq!((len_12 * C::<3>).size(), 36);
/// let len_3 = len_12 / C::<4>;
/// ```
/// ```compile_fail
/// # use composable_layouts::C;
/// // Does not compile; must cleanly divide
/// let v = C::<10> / C::<4>;
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct C<const N: usize>;
