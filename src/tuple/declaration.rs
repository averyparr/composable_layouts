use super::traits::{Combinable, Flattenable, Tuple};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub struct Tup0 {}

impl Tup0 {
    pub const fn new() -> Self {
        Self {}
    }
}

impl const Tuple for Tup0 {
    type Head = Tup0;
    type Tail = Tup0;
    fn split(self) -> (Self::Head, Self::Tail) {
        (Tup0 {}, Tup0 {})
    }
    fn rank() -> usize {
        0
    }
    fn split_mut(&mut self) -> (&mut Self::Head, &mut Self::Tail) {
        panic!("Unable to mutably split Tup0");
    }
    fn split_ref(&self) -> (&Self::Head, &Self::Tail) {
        (&Tup0 {}, &Tup0 {})
    }
}

impl const Flattenable for Tup0 {
    type FlattenedT = ();
    fn flatten(self) -> Self::FlattenedT {
        ()
    }
    fn unflatten(_: Self::FlattenedT) -> Self {
        Self {}
    }
}

macro_rules! impl_tuple {
    ($idx0: literal,) => {};
    ($idxn: literal, $idx_prev: literal$(,)? $($idxes: literal),*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub struct ${concat(Tup,$idxn)}<${concat(V,$idx_prev)}, $(${concat(V, $idxes)}),*> {
            head: ${concat(V, $idx_prev)},
            tail: ${concat(Tup, $idx_prev)}<$(${concat(V,$idxes)}),*>,
        }
        impl<${concat(V, $idx_prev)}, $(${concat(V, $idxes)}),*> ${concat(Tup, $idxn)}<${concat(V,$idx_prev)},$(${concat(V,$idxes)}),*> {
            pub const fn new(${concat(v,$idx_prev)}: ${concat(V, $idx_prev)}, $(${concat(v,$idxes)}: ${concat(V, $idxes)}),*) -> Self {
                Self {
                    head: ${concat(v,$idx_prev)},
                    tail: ${concat(Tup,$idx_prev)}::new($(${concat(v,$idxes)}),*)
                }
            }
        }
        impl<${concat(V, $idx_prev)}: Copy, $(${concat(V, $idxes)}: Copy),*> const Tuple for
            ${concat(Tup,$idxn)}<${concat(V,$idx_prev)}, $(${concat(V, $idxes)}),*>
            {
                type Head = ${concat(V,$idx_prev)};
                type Tail = ${concat(Tup,$idx_prev)}<$(${concat(V,$idxes)}),*>;
                fn split(self) -> (Self::Head, Self::Tail) {
                    (self.head, self.tail)
                }
                fn split_ref(&self) -> (&Self::Head, &Self::Tail) {
                    (&self.head, &self.tail)
                }
                fn split_mut(&mut self) -> (&mut Self::Head, &mut Self::Tail) {
                    (&mut self.head, &mut self.tail)
                }
        }
        impl<${concat(V, $idx_prev)}: Copy, $(${concat(V, $idxes)}: Copy),*> const Flattenable for
            ${concat(Tup, $idxn)}<${concat(V, $idx_prev)}, $(${concat(V, $idxes)}),*> {
                type FlattenedT = (${concat(V, $idx_prev)}, $(${concat(V, $idxes)}),*);
                fn flatten(self) -> Self::FlattenedT {
                    let ($(${concat(v,$idxes)},)*) = self.tail.flatten();
                    (self.head, $(${concat(v,$idxes)},)*)
                }
                fn unflatten(tup: Self::FlattenedT) -> Self {
                    let (head, $(${concat(v,$idxes)},)*) = tup;
                    Self::new(head, $(${concat(v,$idxes)},)*)
                }
            }

        impl<Item: Copy, $(${concat(V, $idxes)}: Copy),*>
        const Combinable<Item> for ${concat(Tup, $idx_prev)}<$(${concat(V, $idxes)},)*> {
            type PrependT = ${concat(Tup, $idxn)}<Item, $(${concat(V, $idxes)}),*>;
            type AppendT = ${concat(Tup, $idxn)}<$(${concat(V, $idxes)},)* Item>;
            fn append(self, item: Item) -> Self::AppendT {
                let ($(${concat(v,$idxes)},)*) = self.flatten();
                ${concat(Tup, $idxn)}::new($(${concat(v,$idxes)},)* item)
            }
            fn prepend(self, item: Item) -> Self::PrependT {
                let ($(${concat(v,$idxes)},)*) = self.flatten();
                ${concat(Tup, $idxn)}::new(item, $(${concat(v,$idxes)}),*)
            }

        }

        impl_tuple!($idx_prev, $($idxes),*);
    };
}

impl_tuple!(15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0);
