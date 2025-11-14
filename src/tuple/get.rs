use super::peano::{Succ, Zero};
use super::traits::{GetByPeano, PeanoInt, Tuple};

impl<PeanoN: const PeanoInt, Tup: [const] Tuple> const GetByPeano<Tup> for Succ<PeanoN>
where
    PeanoN: const GetByPeano<<Tup as Tuple>::Tail>,
{
    type TakenT = <PeanoN as GetByPeano<<Tup as Tuple>::Tail>>::TakenT;
    fn get(tup: Tup) -> Self::TakenT {
        <PeanoN as GetByPeano<_>>::get(tup.split().1)
    }

    fn get_ref(tup: &Tup) -> &Self::TakenT {
        <PeanoN as GetByPeano<_>>::get_ref(tup.split_ref().1)
    }

    fn get_mut(tup: &mut Tup) -> &mut Self::TakenT {
        <PeanoN as GetByPeano<_>>::get_mut(tup.split_mut().1)
    }
}

impl<Tup: [const] Tuple> const GetByPeano<Tup> for Zero {
    type TakenT = <Tup as Tuple>::Head;
    fn get(tup: Tup) -> Self::TakenT {
        tup.split().0
    }
    fn get_ref(tup: &Tup) -> &Self::TakenT {
        tup.split_ref().0
    }
    fn get_mut(tup: &mut Tup) -> &mut Self::TakenT {
        tup.split_mut().0
    }
}
