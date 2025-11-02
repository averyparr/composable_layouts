use crate::IntegralSize;

// Because we can't really deal with variadic structs in Rust right now,
// we fall back to "up-to-a-large-size" tuple implementations.
// While I would like to stamp these out with macros, rust-analyzer doesn't
// keep around the necessary docstrings I want. Thus, we have many copies of the same
// docstrings. Note that most are annotated with ```rs, which preserves syntax highlighting
// but otherwise breaks the doctests' ability to see into the code. The only exception is
// ShapeTuple0.

/// `ShapeTuple`s are ways to abstract around the idea of a multi-dimensional
/// entry in $\mathbb{Z}_+^n$. They have shapes and getter methods.
/// ```
/// # use composable_layouts::{ShapeTuple3, ShapeTuple2, C, D, IntegralSize, Appendable};
/// let SHA_0 = ShapeTuple2::new(C::<4>, D(3));
/// let SHA_1 = ShapeTuple3::new(SHA_0, C::<5>, D(2));
/// assert_eq!(SHA_0.size(), 12);
/// assert_eq!(SHA_0.get::<0>(), C::<4>);
/// assert_eq!(SHA_1.size(), 120);
/// assert_eq!(SHA_1.get::<0>(), SHA_0);
/// assert_eq!(SHA_1.get::<0>().get::<1>(), D(3));
/// let to_append = ShapeTuple2::new(C::<6>, C::<12>);
/// // Note that these type annotations are _not_ necessary.
/// let SHA_2: ShapeTuple3<_, _, _> = SHA_0.append(to_append);
/// assert_eq!(SHA_2, ShapeTuple3::new(C::<4>, D(3), to_append));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeTuple0 {}
/// `ShapeTuple`s are ways to abstract around the idea of a multi-dimensional
/// entry in $\mathbb{Z}_+^n$. They have shapes and getter methods.
/// ```rs
/// # use composable_layouts::{ShapeTuple3, ShapeTuple2, C, D, IntegralSize, Appendable};
/// let SHA_0 = ShapeTuple2::new(C::<4>, D(3));
/// let SHA_1 = ShapeTuple3::new(SHA_0, C::<5>, D(2));
/// assert_eq!(SHA_0.size(), 12);
/// assert_eq!(SHA_0.get::<0>(), C::<4>);
/// assert_eq!(SHA_1.size(), 120);
/// assert_eq!(SHA_1.get::<0>(), SHA_0);
/// assert_eq!(SHA_1.get::<0>().get::<1>(), D(3));
/// let to_append = ShapeTuple2::new(C::<6>, C::<12>);
/// // Note that these type annotations are _not_ necessary.
/// let SHA_2: ShapeTuple3<_, _, _> = SHA_0.append(to_append);
/// assert_eq!(SHA_2, ShapeTuple3::new(C::<4>, D(3), to_append));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeTuple1<V0: IntegralSize> {
    pub(super) v0: V0,
}
/// `ShapeTuple`s are ways to abstract around the idea of a multi-dimensional
/// entry in $\mathbb{Z}_+^n$. They have shapes and getter methods.
/// ```rs
/// # use composable_layouts::{ShapeTuple3, ShapeTuple2, C, D, IntegralSize, Appendable};
/// let SHA_0 = ShapeTuple2::new(C::<4>, D(3));
/// let SHA_1 = ShapeTuple3::new(SHA_0, C::<5>, D(2));
/// assert_eq!(SHA_0.size(), 12);
/// assert_eq!(SHA_0.get::<0>(), C::<4>);
/// assert_eq!(SHA_1.size(), 120);
/// assert_eq!(SHA_1.get::<0>(), SHA_0);
/// assert_eq!(SHA_1.get::<0>().get::<1>(), D(3));
/// let to_append = ShapeTuple2::new(C::<6>, C::<12>);
/// // Note that these type annotations are _not_ necessary.
/// let SHA_2: ShapeTuple3<_, _, _> = SHA_0.append(to_append);
/// assert_eq!(SHA_2, ShapeTuple3::new(C::<4>, D(3), to_append));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeTuple2<V0: IntegralSize, V1: IntegralSize> {
    pub(super) v0: V0,
    pub(super) v1: V1,
}
/// `ShapeTuple`s are ways to abstract around the idea of a multi-dimensional
/// entry in $\mathbb{Z}_+^n$. They have shapes and getter methods.
/// ```rs
/// # use composable_layouts::{ShapeTuple3, ShapeTuple2, C, D, IntegralSize, Appendable};
/// let SHA_0 = ShapeTuple2::new(C::<4>, D(3));
/// let SHA_1 = ShapeTuple3::new(SHA_0, C::<5>, D(2));
/// assert_eq!(SHA_0.size(), 12);
/// assert_eq!(SHA_0.get::<0>(), C::<4>);
/// assert_eq!(SHA_1.size(), 120);
/// assert_eq!(SHA_1.get::<0>(), SHA_0);
/// assert_eq!(SHA_1.get::<0>().get::<1>(), D(3));
/// let to_append = ShapeTuple2::new(C::<6>, C::<12>);
/// // Note that these type annotations are _not_ necessary.
/// let SHA_2: ShapeTuple3<_, _, _> = SHA_0.append(to_append);
/// assert_eq!(SHA_2, ShapeTuple3::new(C::<4>, D(3), to_append));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeTuple3<V0: IntegralSize, V1: IntegralSize, V2: IntegralSize> {
    pub(super) v0: V0,
    pub(super) v1: V1,
    pub(super) v2: V2,
}
/// `ShapeTuple`s are ways to abstract around the idea of a multi-dimensional
/// entry in $\mathbb{Z}_+^n$. They have shapes and getter methods.
/// ```rs
/// # use composable_layouts::{ShapeTuple3, ShapeTuple2, C, D, IntegralSize, Appendable};
/// let SHA_0 = ShapeTuple2::new(C::<4>, D(3));
/// let SHA_1 = ShapeTuple3::new(SHA_0, C::<5>, D(2));
/// assert_eq!(SHA_0.size(), 12);
/// assert_eq!(SHA_0.get::<0>(), C::<4>);
/// assert_eq!(SHA_1.size(), 120);
/// assert_eq!(SHA_1.get::<0>(), SHA_0);
/// assert_eq!(SHA_1.get::<0>().get::<1>(), D(3));
/// let to_append = ShapeTuple2::new(C::<6>, C::<12>);
/// // Note that these type annotations are _not_ necessary.
/// let SHA_2: ShapeTuple3<_, _, _> = SHA_0.append(to_append);
/// assert_eq!(SHA_2, ShapeTuple3::new(C::<4>, D(3), to_append));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeTuple4<V0: IntegralSize, V1: IntegralSize, V2: IntegralSize, V3: IntegralSize> {
    pub(super) v0: V0,
    pub(super) v1: V1,
    pub(super) v2: V2,
    pub(super) v3: V3,
}
/// `ShapeTuple`s are ways to abstract around the idea of a multi-dimensional
/// entry in $\mathbb{Z}_+^n$. They have shapes and getter methods.
/// ```rs
/// # use composable_layouts::{ShapeTuple3, ShapeTuple2, C, D, IntegralSize, Appendable};
/// let SHA_0 = ShapeTuple2::new(C::<4>, D(3));
/// let SHA_1 = ShapeTuple3::new(SHA_0, C::<5>, D(2));
/// assert_eq!(SHA_0.size(), 12);
/// assert_eq!(SHA_0.get::<0>(), C::<4>);
/// assert_eq!(SHA_1.size(), 120);
/// assert_eq!(SHA_1.get::<0>(), SHA_0);
/// assert_eq!(SHA_1.get::<0>().get::<1>(), D(3));
/// let to_append = ShapeTuple2::new(C::<6>, C::<12>);
/// // Note that these type annotations are _not_ necessary.
/// let SHA_2: ShapeTuple3<_, _, _> = SHA_0.append(to_append);
/// assert_eq!(SHA_2, ShapeTuple3::new(C::<4>, D(3), to_append));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeTuple5<
    V0: IntegralSize,
    V1: IntegralSize,
    V2: IntegralSize,
    V3: IntegralSize,
    V4: IntegralSize,
> {
    pub(super) v0: V0,
    pub(super) v1: V1,
    pub(super) v2: V2,
    pub(super) v3: V3,
    pub(super) v4: V4,
}
/// `ShapeTuple`s are ways to abstract around the idea of a multi-dimensional
/// entry in $\mathbb{Z}_+^n$. They have shapes and getter methods.
/// ```rs
/// # use composable_layouts::{ShapeTuple3, ShapeTuple2, C, D, IntegralSize, Appendable};
/// let SHA_0 = ShapeTuple2::new(C::<4>, D(3));
/// let SHA_1 = ShapeTuple3::new(SHA_0, C::<5>, D(2));
/// assert_eq!(SHA_0.size(), 12);
/// assert_eq!(SHA_0.get::<0>(), C::<4>);
/// assert_eq!(SHA_1.size(), 120);
/// assert_eq!(SHA_1.get::<0>(), SHA_0);
/// assert_eq!(SHA_1.get::<0>().get::<1>(), D(3));
/// let to_append = ShapeTuple2::new(C::<6>, C::<12>);
/// // Note that these type annotations are _not_ necessary.
/// let SHA_2: ShapeTuple3<_, _, _> = SHA_0.append(to_append);
/// assert_eq!(SHA_2, ShapeTuple3::new(C::<4>, D(3), to_append));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeTuple6<
    V0: IntegralSize,
    V1: IntegralSize,
    V2: IntegralSize,
    V3: IntegralSize,
    V4: IntegralSize,
    V5: IntegralSize,
> {
    pub(super) v0: V0,
    pub(super) v1: V1,
    pub(super) v2: V2,
    pub(super) v3: V3,
    pub(super) v4: V4,
    pub(super) v5: V5,
}
/// `ShapeTuple`s are ways to abstract around the idea of a multi-dimensional
/// entry in $\mathbb{Z}_+^n$. They have shapes and getter methods.
/// ```rs
/// # use composable_layouts::{ShapeTuple3, ShapeTuple2, C, D, IntegralSize, Appendable};
/// let SHA_0 = ShapeTuple2::new(C::<4>, D(3));
/// let SHA_1 = ShapeTuple3::new(SHA_0, C::<5>, D(2));
/// assert_eq!(SHA_0.size(), 12);
/// assert_eq!(SHA_0.get::<0>(), C::<4>);
/// assert_eq!(SHA_1.size(), 120);
/// assert_eq!(SHA_1.get::<0>(), SHA_0);
/// assert_eq!(SHA_1.get::<0>().get::<1>(), D(3));
/// let to_append = ShapeTuple2::new(C::<6>, C::<12>);
/// // Note that these type annotations are _not_ necessary.
/// let SHA_2: ShapeTuple3<_, _, _> = SHA_0.append(to_append);
/// assert_eq!(SHA_2, ShapeTuple3::new(C::<4>, D(3), to_append));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeTuple7<
    V0: IntegralSize,
    V1: IntegralSize,
    V2: IntegralSize,
    V3: IntegralSize,
    V4: IntegralSize,
    V5: IntegralSize,
    V6: IntegralSize,
> {
    pub(super) v0: V0,
    pub(super) v1: V1,
    pub(super) v2: V2,
    pub(super) v3: V3,
    pub(super) v4: V4,
    pub(super) v5: V5,
    pub(super) v6: V6,
}
/// `ShapeTuple`s are ways to abstract around the idea of a multi-dimensional
/// entry in $\mathbb{Z}_+^n$. They have shapes and getter methods.
/// ```rs
/// # use composable_layouts::{ShapeTuple3, ShapeTuple2, C, D, IntegralSize, Appendable};
/// let SHA_0 = ShapeTuple2::new(C::<4>, D(3));
/// let SHA_1 = ShapeTuple3::new(SHA_0, C::<5>, D(2));
/// assert_eq!(SHA_0.size(), 12);
/// assert_eq!(SHA_0.get::<0>(), C::<4>);
/// assert_eq!(SHA_1.size(), 120);
/// assert_eq!(SHA_1.get::<0>(), SHA_0);
/// assert_eq!(SHA_1.get::<0>().get::<1>(), D(3));
/// let to_append = ShapeTuple2::new(C::<6>, C::<12>);
/// // Note that these type annotations are _not_ necessary.
/// let SHA_2: ShapeTuple3<_, _, _> = SHA_0.append(to_append);
/// assert_eq!(SHA_2, ShapeTuple3::new(C::<4>, D(3), to_append));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeTuple8<
    V0: IntegralSize,
    V1: IntegralSize,
    V2: IntegralSize,
    V3: IntegralSize,
    V4: IntegralSize,
    V5: IntegralSize,
    V6: IntegralSize,
    V7: IntegralSize,
> {
    pub(super) v0: V0,
    pub(super) v1: V1,
    pub(super) v2: V2,
    pub(super) v3: V3,
    pub(super) v4: V4,
    pub(super) v5: V5,
    pub(super) v6: V6,
    pub(super) v7: V7,
}

/// `ShapeTuple`s are ways to abstract around the idea of a multi-dimensional
/// entry in $\mathbb{Z}_+^n$. They have shapes and getter methods.
/// ```rs
/// # use composable_layouts::{ShapeTuple3, ShapeTuple2, C, D, IntegralSize, Appendable};
/// let SHA_0 = ShapeTuple2::new(C::<4>, D(3));
/// let SHA_1 = ShapeTuple3::new(SHA_0, C::<5>, D(2));
/// assert_eq!(SHA_0.size(), 12);
/// assert_eq!(SHA_0.get::<0>(), C::<4>);
/// assert_eq!(SHA_1.size(), 120);
/// assert_eq!(SHA_1.get::<0>(), SHA_0);
/// assert_eq!(SHA_1.get::<0>().get::<1>(), D(3));
/// let to_append = ShapeTuple2::new(C::<6>, C::<12>);
/// // Note that these type annotations are _not_ necessary.
/// let SHA_2: ShapeTuple3<_, _, _> = SHA_0.append(to_append);
/// assert_eq!(SHA_2, ShapeTuple3::new(C::<4>, D(3), to_append));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeTuple9<
    V0: IntegralSize,
    V1: IntegralSize,
    V2: IntegralSize,
    V3: IntegralSize,
    V4: IntegralSize,
    V5: IntegralSize,
    V6: IntegralSize,
    V7: IntegralSize,
    V8: IntegralSize,
> {
    pub(super) v0: V0,
    pub(super) v1: V1,
    pub(super) v2: V2,
    pub(super) v3: V3,
    pub(super) v4: V4,
    pub(super) v5: V5,
    pub(super) v6: V6,
    pub(super) v7: V7,
    pub(super) v8: V8,
}

/// `ShapeTuple`s are ways to abstract around the idea of a multi-dimensional
/// entry in $\mathbb{Z}_+^n$. They have shapes and getter methods.
/// ```rs
/// # use composable_layouts::{ShapeTuple3, ShapeTuple2, C, D, IntegralSize, Appendable};
/// let SHA_0 = ShapeTuple2::new(C::<4>, D(3));
/// let SHA_1 = ShapeTuple3::new(SHA_0, C::<5>, D(2));
/// assert_eq!(SHA_0.size(), 12);
/// assert_eq!(SHA_0.get::<0>(), C::<4>);
/// assert_eq!(SHA_1.size(), 120);
/// assert_eq!(SHA_1.get::<0>(), SHA_0);
/// assert_eq!(SHA_1.get::<0>().get::<1>(), D(3));
/// let to_append = ShapeTuple2::new(C::<6>, C::<12>);
/// // Note that these type annotations are _not_ necessary.
/// let SHA_2: ShapeTuple3<_, _, _> = SHA_0.append(to_append);
/// assert_eq!(SHA_2, ShapeTuple3::new(C::<4>, D(3), to_append));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeTuple10<
    V0: IntegralSize,
    V1: IntegralSize,
    V2: IntegralSize,
    V3: IntegralSize,
    V4: IntegralSize,
    V5: IntegralSize,
    V6: IntegralSize,
    V7: IntegralSize,
    V8: IntegralSize,
    V9: IntegralSize,
> {
    pub(super) v0: V0,
    pub(super) v1: V1,
    pub(super) v2: V2,
    pub(super) v3: V3,
    pub(super) v4: V4,
    pub(super) v5: V5,
    pub(super) v6: V6,
    pub(super) v7: V7,
    pub(super) v8: V8,
    pub(super) v9: V9,
}
