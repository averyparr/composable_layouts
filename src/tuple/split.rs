use crate::{IntegralSize, traits::TupleSplit};

use super::definition::*;

macro_rules! impl_split {
    ($id: ident; $($idx_head: literal),* ; $($idx_tail: literal),*| $count_head: literal, $count_tail: literal, $count: literal) => {
        impl<$(${concat(V, $idx_head)}: IntegralSize,)* $(${concat(V, $idx_tail)}: IntegralSize),*> const TupleSplit<$count_head> for
            ${concat($id,$count)}<$(${concat(V, $idx_head)},)* $(${concat(V, $idx_tail)}),*> {
                type Head = ${concat($id, $count_head)}<$(${concat(V, $idx_head)}),*>;
                type Tail = ${concat($id, $count_tail)}<$(${concat(V, $idx_tail)}),*>;
                fn split(self) -> (Self::Head, Self::Tail) {
                    (
                        Self::Head::new($(self.${concat(v,$idx_head)}),*),
                        Self::Tail::new($(self.${concat(v,$idx_tail)}),*),
                    )
                }
        }
    };
}

impl_split!(ShapeTuple; ; | 0, 0, 0);

impl_split!(ShapeTuple; 0; | 1, 0, 1);
impl_split!(ShapeTuple; ; 0| 0, 1, 1);

impl_split!(ShapeTuple; 0, 1;| 2, 0, 2);
impl_split!(ShapeTuple; 0; 1 | 1, 1, 2);
impl_split!(ShapeTuple;;0, 1 | 0, 2, 2);

impl_split!(ShapeTuple; 0, 1, 2;| 3, 0, 3);
impl_split!(ShapeTuple; 0, 1; 2 | 2, 1, 3);
impl_split!(ShapeTuple; 0; 1, 2 | 1, 2, 3);
impl_split!(ShapeTuple;;0, 1, 2 | 0, 3, 3);

impl_split!(ShapeTuple; 0, 1, 2, 3;| 4, 0, 4);
impl_split!(ShapeTuple; 0, 1, 2; 3 | 3, 1, 4);
impl_split!(ShapeTuple; 0, 1; 2, 3 | 2, 2, 4);
impl_split!(ShapeTuple; 0; 1, 2, 3 | 1, 3, 4);
impl_split!(ShapeTuple;;0, 1, 2, 3 | 0, 4, 4);

impl_split!(ShapeTuple; 0, 1, 2, 3, 4;| 5, 0, 5);
impl_split!(ShapeTuple; 0, 1, 2, 3; 4 | 4, 1, 5);
impl_split!(ShapeTuple; 0, 1, 2; 3, 4 | 3, 2, 5);
impl_split!(ShapeTuple; 0, 1; 2, 3, 4 | 2, 3, 5);
impl_split!(ShapeTuple; 0; 1, 2, 3, 4 | 1, 4, 5);
impl_split!(ShapeTuple;;0, 1, 2, 3, 4 | 0, 5, 5);

impl_split!(ShapeTuple; 0, 1, 2, 3, 4, 5;| 6, 0, 6);
impl_split!(ShapeTuple; 0, 1, 2, 3, 4; 5 | 5, 1, 6);
impl_split!(ShapeTuple; 0, 1, 2, 3; 4, 5 | 4, 2, 6);
impl_split!(ShapeTuple; 0, 1, 2; 3, 4, 5 | 3, 3, 6);
impl_split!(ShapeTuple; 0, 1; 2, 3, 4, 5 | 2, 4, 6);
impl_split!(ShapeTuple; 0; 1, 2, 3, 4, 5 | 1, 5, 6);
impl_split!(ShapeTuple;;0, 1, 2, 3, 4, 5 | 0, 6, 6);

impl_split!(ShapeTuple; 0, 1, 2, 3, 4, 5, 6;| 7, 0, 7);
impl_split!(ShapeTuple; 0, 1, 2, 3, 4, 5; 6 | 6, 1, 7);
impl_split!(ShapeTuple; 0, 1, 2, 3, 4; 5, 6 | 5, 2, 7);
impl_split!(ShapeTuple; 0, 1, 2, 3; 4, 5, 6 | 4, 3, 7);
impl_split!(ShapeTuple; 0, 1, 2; 3, 4, 5, 6 | 3, 4, 7);
impl_split!(ShapeTuple; 0, 1; 2, 3, 4, 5, 6 | 2, 5, 7);
impl_split!(ShapeTuple; 0; 1, 2, 3, 4, 5, 6 | 1, 6, 7);
impl_split!(ShapeTuple;;0, 1, 2, 3, 4, 5, 6 | 0, 7, 7);

impl_split!(ShapeTuple; 0, 1, 2, 3, 4, 5, 6, 7;| 8, 0, 8);
impl_split!(ShapeTuple; 0, 1, 2, 3, 4, 5, 6; 7 | 7, 1, 8);
impl_split!(ShapeTuple; 0, 1, 2, 3, 4, 5; 6, 7 | 6, 2, 8);
impl_split!(ShapeTuple; 0, 1, 2, 3, 4; 5, 6, 7 | 5, 3, 8);
impl_split!(ShapeTuple; 0, 1, 2, 3; 4, 5, 6, 7 | 4, 4, 8);
impl_split!(ShapeTuple; 0, 1, 2; 3, 4, 5, 6, 7 | 3, 5, 8);
impl_split!(ShapeTuple; 0, 1; 2, 3, 4, 5, 6, 7 | 2, 6, 8);
impl_split!(ShapeTuple; 0; 1, 2, 3, 4, 5, 6, 7 | 1, 7, 8);
impl_split!(ShapeTuple;;0, 1, 2, 3, 4, 5, 6, 7 | 0, 8, 8);

impl_split!(ShapeTuple; 0, 1, 2, 3, 4, 5, 6, 7, 8;| 9, 0, 9);
impl_split!(ShapeTuple; 0, 1, 2, 3, 4, 5, 6, 7; 8 | 8, 1, 9);
impl_split!(ShapeTuple; 0, 1, 2, 3, 4, 5, 6; 7, 8 | 7, 2, 9);
impl_split!(ShapeTuple; 0, 1, 2, 3, 4, 5; 6, 7, 8 | 6, 3, 9);
impl_split!(ShapeTuple; 0, 1, 2, 3, 4; 5, 6, 7, 8 | 5, 4, 9);
impl_split!(ShapeTuple; 0, 1, 2, 3; 4, 5, 6, 7, 8 | 4, 5, 9);
impl_split!(ShapeTuple; 0, 1, 2; 3, 4, 5, 6, 7, 8 | 3, 6, 9);
impl_split!(ShapeTuple; 0, 1; 2, 3, 4, 5, 6, 7, 8 | 2, 7, 9);
impl_split!(ShapeTuple; 0; 1, 2, 3, 4, 5, 6, 7, 8 | 1, 8, 9);
impl_split!(ShapeTuple;;0, 1, 2, 3, 4, 5, 6, 7, 8 | 0, 9, 9);

impl_split!(ShapeTuple; 0, 1, 2, 3, 4, 5, 6, 7, 8, 9;| 10, 0, 10);
impl_split!(ShapeTuple; 0, 1, 2, 3, 4, 5, 6, 7, 8; 9 | 9, 1, 10);
impl_split!(ShapeTuple; 0, 1, 2, 3, 4, 5, 6, 7; 8, 9 | 8, 2, 10);
impl_split!(ShapeTuple; 0, 1, 2, 3, 4, 5, 6; 7, 8, 9 | 7, 3, 10);
impl_split!(ShapeTuple; 0, 1, 2, 3, 4, 5; 6, 7, 8, 9 | 6, 4, 10);
impl_split!(ShapeTuple; 0, 1, 2, 3, 4; 5, 6, 7, 8, 9 | 5, 5, 10);
impl_split!(ShapeTuple; 0, 1, 2, 3; 4, 5, 6, 7, 8, 9 | 4, 6, 10);
impl_split!(ShapeTuple; 0, 1, 2; 3, 4, 5, 6, 7, 8, 9 | 3, 7, 10);
impl_split!(ShapeTuple; 0, 1; 2, 3, 4, 5, 6, 7, 8, 9 | 2, 8, 10);
impl_split!(ShapeTuple; 0; 1, 2, 3, 4, 5, 6, 7, 8, 9 | 1, 9, 10);
impl_split!(ShapeTuple;;0, 1, 2, 3, 4, 5, 6, 7, 8, 9 | 0, 10, 10);
