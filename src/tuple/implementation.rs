use super::definition::*;
use crate::traits::{IntegralSize, TupleGet, TupleSize};

macro_rules! tuple_get_impl {
    ($tuple_id: ident ; $($idx: literal),* ; $idxn: literal ; $idximpl: literal) => {
        impl<$(${concat(V,$idx)}: IntegralSize),*> const TupleGet<$idximpl> for $tuple_id<$(${concat(V,$idx)}),*>
        {
            type Elem = ${concat(V,$idximpl)};
            fn inner_get(self) -> Self::Elem {
                self.${concat(v,$idximpl)}
            }
            fn inner_get_ref(&self) -> &Self::Elem {
                &self.${concat(v,$idximpl)}
            }
            fn inner_get_mut(&mut self) -> &mut Self::Elem {
                &mut self.${concat(v,$idximpl)}
            }
        }
    };
    ($tuple_id: ident ; $($idx: tt),* ; $idxn: literal ; $idximpl0: literal, $($idximpl: literal),+) => {
        tuple_get_impl!($tuple_id ; $($idx),* ; $idxn ; $idximpl0);
        tuple_get_impl!($tuple_id ; $($idx),* ; $idxn ; $($idximpl),*);
    };
}

macro_rules! tuple_declare {
    ($tuple_id: ident,) => {};
    ($tuple_id: ident, $($idx: literal),* ; $idxn: literal) => {
        // pub struct ${concat($tuple_id,$idxn)}<$(${concat(V,$idx)}: IntegralSize),*>{$(${concat(v,$idx)}: ${concat(V,$idx)},)*}
        impl<$(${concat(V,$idx)}: [const] IntegralSize),*> const IntegralSize for ${concat($tuple_id,$idxn)}<$(${concat(V,$idx)}),*> {
            fn size(&self) -> usize {
                1 $(* self.${concat(v,$idx)}.size())*
            }
        }
        impl<$(${concat(V,$idx)}: [const] IntegralSize),*> const TupleSize for ${concat($tuple_id,$idxn)}<$(${concat(V,$idx)}),*> {
            const SIZE: usize = 0 $(+ ($idx,1).1)*;
        }
        impl<$(${concat(V,$idx)}: IntegralSize),*> ${concat($tuple_id,$idxn)}<$(${concat(V,$idx)}),*> {
            pub const fn new($(${concat(v,$idx)}: ${concat(V,$idx)}),*) -> Self {
                Self{$(${concat(v,$idx)}),*}
            }

            pub const fn get<const N: usize>(self) -> <Self as TupleGet<N>>::Elem
            where
                Self: [const] TupleGet<N>,
            {
                TupleGet::<N>::inner_get(self)
            }
            pub const fn get_ref<const N: usize>(&self) -> &<Self as TupleGet<N>>::Elem
            where
                Self: [const] TupleGet<N>,
            {
                TupleGet::<N>::inner_get_ref(self)
            }
            pub const fn get_mut<const N: usize>(&mut self) -> &mut <Self as TupleGet<N>>::Elem
            where
                Self: [const] TupleGet<N>,
            {
                TupleGet::<N>::inner_get_mut(self)
            }
        }

        tuple_get_impl!(${concat($tuple_id,$idxn)} ; $($idx),* ; $idxn ; $($idx),*);
    };
}

impl ShapeTuple0 {
    pub const fn new() -> Self {
        Self {}
    }
}

impl const IntegralSize for ShapeTuple0 {
    fn size(&self) -> usize {
        0
    }
}
impl const TupleSize for ShapeTuple0 {
    const SIZE: usize = 0;
}

tuple_declare!(ShapeTuple, 0; 1);
tuple_declare!(ShapeTuple, 0, 1; 2);
tuple_declare!(ShapeTuple, 0, 1, 2; 3);
tuple_declare!(ShapeTuple, 0, 1, 2, 3; 4);
tuple_declare!(ShapeTuple, 0, 1, 2, 3, 4; 5);
tuple_declare!(ShapeTuple, 0, 1, 2, 3, 4, 5; 6);
tuple_declare!(ShapeTuple, 0, 1, 2, 3, 4, 5, 6; 7);
tuple_declare!(ShapeTuple, 0, 1, 2, 3, 4, 5, 6, 7; 8);
tuple_declare!(ShapeTuple, 0, 1, 2, 3, 4, 5, 6, 7, 8; 9);
tuple_declare!(ShapeTuple, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9; 10);
