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
pub use tuple::*;

#[test]
fn void() {
    let v = Tuple3::new(D(10), C::<2>, D(3));
    let x = v.append(Tuple2::new(C::<1>, C::<4>));
    assert!(x.size() == 10 * 2 * 3 * 1 * 4);
}
