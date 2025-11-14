use super::traits::PeanoInt;

pub struct Zero;
pub struct Succ<Prev: PeanoInt>(std::marker::PhantomData<Prev>);

impl const PeanoInt for Zero {
    type SuccT = Succ<Self>;
    fn idx() -> usize {
        0
    }
}

impl<PeanoN: const PeanoInt> const PeanoInt for Succ<PeanoN> {
    type SuccT = Succ<Self>;
    fn idx() -> usize {
        1 + PeanoN::idx()
    }
}

pub struct Peano<const N: usize>;

#[const_trait]
pub trait AssocPeano {
    type AssocT: const PeanoInt;
}

impl const AssocPeano for Peano<0> {
    type AssocT = Zero;
}

macro_rules! assoc_peano {
    ($assoc_peano: literal,) => {};
    ($idx_max: literal, $idx_prev: literal$(,)? $($indices: literal),*) => {
        impl const AssocPeano for Peano<$idx_max> {
            type AssocT = Succ<<Peano<$idx_prev> as AssocPeano>::AssocT>;
        }
        assoc_peano!($idx_prev, $($indices),*);
    };
}

assoc_peano!(15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0);
