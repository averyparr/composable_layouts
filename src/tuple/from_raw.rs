use super::definition::*;
use crate::IntegralSize;

macro_rules! impl_from {
    ($id: ident, $($idx: literal),* ; $numel: literal) => {
        impl<$(${concat(V, $idx)}: IntegralSize),*> From<($(${concat(V, $idx)},)*)> for ${concat($id,$numel)}<$(${concat(V, $idx)}),*> {
            fn from(($(${concat(v,$idx)},)*): ($(${concat(V, $idx)},)*)) -> Self {
                Self::new($(${concat(v, $idx)}),*)
            }
        }
    };
}

impl_from!(ShapeTuple,; 0);
impl_from!(ShapeTuple, 0 ; 1);
impl_from!(ShapeTuple, 0, 1; 2);
impl_from!(ShapeTuple, 0, 1, 2; 3);
impl_from!(ShapeTuple, 0, 1, 2, 3; 4);
impl_from!(ShapeTuple, 0, 1, 2, 3, 4; 5);
impl_from!(ShapeTuple, 0, 1, 2, 3, 4, 5; 6);
impl_from!(ShapeTuple, 0, 1, 2, 3, 4, 5, 6; 7);
impl_from!(ShapeTuple, 0, 1, 2, 3, 4, 5, 6, 7; 8);
impl_from!(ShapeTuple, 0, 1, 2, 3, 4, 5, 6, 7, 8; 9);
impl_from!(ShapeTuple, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9; 10);
