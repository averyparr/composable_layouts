use crate::{C, D, traits::IntegralSize};

impl const IntegralSize for D {
    fn size(&self) -> usize {
        self.0
    }
}

impl<const N: usize> const IntegralSize for C<N> {
    fn size(&self) -> usize {
        N
    }
}
