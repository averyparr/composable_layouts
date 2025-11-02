use super::definition::*;
use crate::{Appendable, IntegralSize};

macro_rules! pop {
    () => {};
    ($x: tt) => {
        $x
    };
    ($x: tt, $($y: tt),*) => {
        $x
    };
}

macro_rules! impl_append {
    ($tup: ident ; $next: literal, $curr: literal) => {};
    ($tup: ident ; $next: literal, ) => {};
    (inner, $curr_tup: ident, $next_tup: ident, $new_idx: literal, $($idx: literal),+) => {
        impl<${concat(V,$new_idx)}: [const] IntegralSize, $(${concat(V,$idx)}: IntegralSize),*> const Appendable<${concat(V, $new_idx)}> for $curr_tup<$(${concat(V,$idx)}),*> {
            type AfterAppendT = $next_tup<$(${concat(V,$idx)}),*, ${concat(V,$new_idx)}>;

            fn append(self, to_append: ${concat(V, $new_idx)}) -> Self::AfterAppendT {
                const IDX: usize = pop!($($idx),*);
                $next_tup::new($(self.get::<{IDX - $idx}>()),*, to_append)
            }
        }
    };
    ($tup: ident ; $next: literal, $curr: literal, $($idx: literal),*) => {
        impl_append!(inner, ${concat($tup, $curr)}, ${concat($tup, $next)}, $curr, $($idx),*);
        impl_append!($tup ; $curr, $($idx),*);
    };
}

impl<V0: [const] IntegralSize> const Appendable<V0> for ShapeTuple0 {
    type AfterAppendT = ShapeTuple1<V0>;
    fn append(self, to_append: V0) -> Self::AfterAppendT {
        ShapeTuple1::new(to_append)
    }
}

impl_append!(ShapeTuple ; 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0);
