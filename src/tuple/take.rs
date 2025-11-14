use super::peano::{AssocPeano, Peano, Succ, Zero};
use super::prelude::*;
use super::traits::{Combinable, GetByPeano, PeanoInt, Tuple};

#[const_trait]
pub trait TakeFromPeano<PeanoN: PeanoInt, PeanoM: PeanoInt>: [const] Tuple {
    type TakenT;
    fn take_peano(self) -> Self::TakenT
    where
        Self: Sized,
        PeanoN: GetByPeano<Self>;
}

#[const_trait]
pub trait TakeByInts<const N: usize, const M: usize>: [const] Tuple {
    type TakenT;
    fn take_as_int_trait(self) -> Self::TakenT;
}

#[const_trait]
pub trait Take: [const] Tuple {
    fn take<const N: usize, const M: usize>(self) -> <Self as TakeByInts<N, M>>::TakenT
    where
        Self: [const] TakeByInts<N, M> + Sized,
    {
        TakeByInts::<N, M>::take_as_int_trait(self)
    }
}

impl<PeanoN, PeanoM, T: [const] Tuple> const TakeFromPeano<Succ<PeanoN>, Succ<PeanoM>> for T
where
    PeanoN: const PeanoInt,
    PeanoM: const PeanoInt,
    <T as Tuple>::Tail: [const] TakeFromPeano<PeanoN, PeanoM>,
    PeanoN: GetByPeano<<T as Tuple>::Tail>,
{
    type TakenT = <<T as Tuple>::Tail as TakeFromPeano<PeanoN, PeanoM>>::TakenT;
    fn take_peano(self) -> Self::TakenT {
        TakeFromPeano::<PeanoN, PeanoM>::take_peano(self.split().1)
    }
}

impl<PeanoM, T: [const] Tuple> const TakeFromPeano<Zero, Succ<PeanoM>> for T
where
    PeanoM: const PeanoInt,
    <T as Tuple>::Tail: [const] TakeFromPeano<Zero, PeanoM>,
    <<T as Tuple>::Tail as TakeFromPeano<Zero, PeanoM>>::TakenT:
        [const] Combinable<<T as Tuple>::Head>,
{
    type TakenT = <<<T as Tuple>::Tail as TakeFromPeano<Zero, PeanoM>>::TakenT as Combinable<
        <T as Tuple>::Head,
    >>::PrependT;
    fn take_peano(self) -> Self::TakenT {
        let (head, tail) = self.split();
        TakeFromPeano::<Zero, PeanoM>::take_peano(tail).prepend(head)
    }
}

impl<T: [const] Tuple + Copy> const TakeFromPeano<Zero, Zero> for T {
    type TakenT = Tup0;
    fn take_peano(self) -> Self::TakenT
    where
        Self: Sized,
        Zero: GetByPeano<Self>,
    {
        Tup0::new()
    }
}

impl<const N: usize, const M: usize, T: [const] Tuple> const TakeByInts<N, M> for T
where
    Peano<N>: AssocPeano,
    Peano<M>: AssocPeano,
    <Peano<N> as AssocPeano>::AssocT: GetByPeano<T>,
    T: [const] TakeFromPeano<<Peano<N> as AssocPeano>::AssocT, <Peano<M> as AssocPeano>::AssocT>,
{
    type TakenT = <Self as TakeFromPeano<
        <Peano<N> as AssocPeano>::AssocT,
        <Peano<M> as AssocPeano>::AssocT,
    >>::TakenT;
    fn take_as_int_trait(self) -> Self::TakenT {
        <Self as TakeFromPeano<
            <Peano<N> as AssocPeano>::AssocT,
            <Peano<M> as AssocPeano>::AssocT,
        >>::take_peano(self)
    }
}

impl<T: [const] Tuple> const Take for T {}

#[cfg(test)]
mod test {
    use super::*;

    use super::super::{
        peano::{AssocPeano, Peano},
        *,
    };

    #[test]
    fn take_with_peano_works() {
        let v =
            TakeFromPeano::<<Peano<3> as AssocPeano>::AssocT, <Peano<5> as AssocPeano>::AssocT>::take_peano(
                Tup6::new(0, 1, 2, 3, 4, 5),
            );
        assert_eq!(v, Tup2::new(3, 4));
    }

    #[test]
    fn take_with_ints_works() {
        let v0 = Tup6::new(0, 1, 2, 3, 4, 5);

        let v1 = v0.take::<2, 5>();
        assert_eq!(v1, Tup3::new(2, 3, 4));
    }
}
