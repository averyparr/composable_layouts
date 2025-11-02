#![deny(unfulfilled_lint_expectations)]
#![feature(const_trait_impl, macro_metavar_expr_concat)]
#![allow(dead_code)]
// incomplete features
#![allow(incomplete_features)]
#![feature(generic_const_exprs)]

mod integer;
mod traits;
mod tuple;

pub use integer::{C, D};
pub use traits::{Appendable, IntegralSize, TupleGet};
pub use tuple::definition::*;

fn void() {
    ShapeTuple0 {};
}
