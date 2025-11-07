use std::ops::DerefMut;

use crate::{
    C, D,
    traits::{IsSame, Mod},
};

impl<const N: usize, const M: usize> std::ops::Mul<C<M>> for C<N>
where
    [(); N * M]:,
{
    type Output = C<{ N * M }>;
    fn mul(self, _: C<M>) -> Self::Output {
        C::<{ N * M }>
    }
}

impl<const N: usize, const M: usize> std::ops::Add<C<M>> for C<N>
where
    [(); N + M]:,
{
    type Output = C<{ N + M }>;
    fn add(self, _: C<M>) -> Self::Output {
        C::<{ N + M }>
    }
}

impl<const N: usize, const M: usize> std::ops::Div<C<M>> for C<N>
where
    [(); N / M]:,
    C<0>: IsSame<C<{ Mod::<N, M>::VALUE }>>,
{
    type Output = C<{ N / M }>;
    fn div(self, _: C<M>) -> Self::Output {
        C::<{ N / M }>
    }
}

impl<const N: usize> std::ops::Add<C<N>> for D {
    type Output = D;
    fn add(self, _: C<N>) -> Self::Output {
        D(self.0 + N)
    }
}

impl<const N: usize> std::ops::Add<D> for C<N> {
    type Output = D;
    fn add(self, rhs: D) -> Self::Output {
        D(N + rhs.0)
    }
}

impl<const N: usize> std::ops::Mul<C<N>> for D {
    type Output = D;
    fn mul(self, _: C<N>) -> Self::Output {
        D(self.0 * N)
    }
}

impl<const N: usize> std::ops::Mul<D> for C<N> {
    type Output = D;
    fn mul(self, rhs: D) -> Self::Output {
        D(N * rhs.0)
    }
}

impl<const N: usize> std::ops::Div<C<N>> for D {
    type Output = D;
    fn div(self, _: C<N>) -> Self::Output {
        assert!(self.0 % N == 0, "{} not divisible by {N}", self.0);
        D(self.0 / N)
    }
}

impl<const N: usize> std::ops::Div<D> for C<N> {
    type Output = D;
    fn div(self, rhs: D) -> Self::Output {
        assert!(N % rhs.0 == 0, "{N} not divisible by {}", rhs.0);
        D(N / rhs.0)
    }
}

impl std::ops::Add<D> for D {
    type Output = D;
    fn add(self, rhs: D) -> Self::Output {
        D(self.0 + rhs.0)
    }
}

impl std::ops::Mul<D> for D {
    type Output = D;
    fn mul(self, rhs: D) -> Self::Output {
        D(self.0 * rhs.0)
    }
}

impl std::ops::Div<D> for D {
    type Output = D;
    fn div(self, rhs: D) -> Self::Output {
        assert!(self.0 % rhs.0 == 0, "{} not divisible by {}", self.0, rhs.0);
        D(self.0 / rhs.0)
    }
}

impl PartialEq<usize> for D {
    fn eq(&self, other: &usize) -> bool {
        self.0 == *other
    }
}

impl PartialEq<D> for usize {
    fn eq(&self, other: &D) -> bool {
        *self == other.0
    }
}
