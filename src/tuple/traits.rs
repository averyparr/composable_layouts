use super::peano::{AssocPeano, Peano};

#[const_trait]
pub trait PeanoInt {
    type SuccT;
    fn idx() -> usize;
}

#[const_trait]
pub trait Tuple {
    type Head: Copy;
    type Tail: [const] Tuple + Copy;
    fn rank() -> usize {
        1 + Self::Tail::rank()
    }
    fn get_rank(&self) -> usize {
        Self::rank()
    }
    fn split(self) -> (Self::Head, Self::Tail);
    fn split_ref(&self) -> (&Self::Head, &Self::Tail);
    fn split_mut(&mut self) -> (&mut Self::Head, &mut Self::Tail);
}

#[const_trait]
pub trait GetByPeano<Tup: Tuple>: PeanoInt {
    type TakenT;
    fn get(tup: Tup) -> Self::TakenT;
    fn get_ref(tup: &Tup) -> &Self::TakenT;
    fn get_mut(tup: &mut Tup) -> &mut Self::TakenT;
}

#[const_trait]
pub trait Flattenable {
    type FlattenedT;
    fn flatten(self) -> Self::FlattenedT;
    fn unflatten(tup: Self::FlattenedT) -> Self;
}

#[const_trait]
pub trait Combinable<Item>: [const] Tuple {
    type PrependT: [const] Tuple;
    type AppendT: [const] Tuple;
    fn append(self, item: Item) -> Self::AppendT;
    fn prepend(self, item: Item) -> Self::PrependT;
}

#[const_trait]
pub trait TupleGet: [const] Tuple {
    fn get<const N: usize>(self) -> <Self as TupleGetElement<N>>::ElementT
    where
        Self: [const] TupleGetElement<N> + Sized,
    {
        TupleGetElement::<N>::get(self)
    }
    fn get_ref<const N: usize>(&self) -> &<Self as TupleGetElement<N>>::ElementT
    where
        Self: [const] TupleGetElement<N>,
    {
        TupleGetElement::<N>::get_ref(self)
    }
    fn get_mut<const N: usize>(&mut self) -> &mut <Self as TupleGetElement<N>>::ElementT
    where
        Self: [const] TupleGetElement<N>,
    {
        TupleGetElement::<N>::get_mut(self)
    }
}

#[const_trait]
pub trait TupleGetElement<const N: usize>: [const] Tuple {
    type ElementT;
    fn get(self) -> Self::ElementT;
    fn get_ref(&self) -> &Self::ElementT;
    fn get_mut(&mut self) -> &mut Self::ElementT;
}

impl<const N: usize, T: [const] Tuple> const TupleGetElement<N> for T
where
    Peano<N>: AssocPeano,
    <Peano<N> as AssocPeano>::AssocT: [const] GetByPeano<T>,
{
    type ElementT = <<Peano<N> as AssocPeano>::AssocT as GetByPeano<Self>>::TakenT;
    fn get(self) -> Self::ElementT {
        <<Peano<N> as AssocPeano>::AssocT as GetByPeano<Self>>::get(self)
    }
    fn get_ref(&self) -> &Self::ElementT {
        <<Peano<N> as AssocPeano>::AssocT as GetByPeano<Self>>::get_ref(self)
    }
    fn get_mut(&mut self) -> &mut Self::ElementT {
        <<Peano<N> as AssocPeano>::AssocT as GetByPeano<Self>>::get_mut(self)
    }
}

impl<T: [const] Tuple> const TupleGet for T {}
