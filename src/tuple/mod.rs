#![expect(unused_imports)]

mod declaration;
mod get;
mod peano;
mod take;
mod traits;

pub(super) mod prelude {
    pub use super::declaration::*;
}

pub(super) use take::Take;
pub(super) use traits::{Combinable, Flattenable, Tuple, TupleGet};

#[cfg(test)]
mod test {
    use super::traits::Combinable;

    use super::prelude::*;
    use super::*;

    type ExampleT = Tup3<isize, Tup2<bool, i32>, i8>;
    const fn example() -> ExampleT {
        Tup3::new(3isize, Tup2::new(true, 3i32), 0i8)
    }

    #[test]
    fn flatten_works() {
        const CORRECT_FLAT: (isize, Tup2<bool, i32>, i8) = (3isize, Tup2::new(true, 3i32), 0i8);
        const X: ExampleT = example();
        const FLAT: (isize, Tup2<bool, i32>, i8) = X.flatten();
        assert_eq!(FLAT, CORRECT_FLAT);
    }

    #[test]
    fn get_works() {
        const X: ExampleT = example();
        const X0: isize = X.get::<0>();
        assert_eq!(X0, 3);
        const X1: Tup2<bool, i32> = X.get::<1>();
        assert_eq!(X1, Tup2::new(true, 3));
        assert_eq!(X.get::<1>().get::<1>(), 3);
        assert_eq!(X.get::<1>().get::<0>(), true);
        assert_eq!(X.get::<2>(), 0);
    }

    #[test]
    fn append_works() {
        const X: ExampleT = example();

        type ItemT = Tup3<Tup1<f64>, bool, u8>;
        type AppendT = <ExampleT as Combinable<ItemT>>::AppendT;

        const ITEM: ItemT = Tup3::new(Tup1::new(0.0), true, 0u8);

        const Y: AppendT = X.append(ITEM);
        assert_eq!(Y.get::<0>(), X.get::<0>());
        assert_eq!(Y.get::<1>(), X.get::<1>());
        assert_eq!(Y.get::<2>(), X.get::<2>());
        assert_eq!(Y.get::<3>(), ITEM);
        assert_eq!(Y.get_rank(), 4);
    }

    #[test]
    fn prepend_works() {
        const X: ExampleT = example();

        type ItemT = Tup3<Tup1<f64>, bool, u8>;
        type PrependT = <ExampleT as Combinable<ItemT>>::PrependT;

        const ITEM: ItemT = Tup3::new(Tup1::new(0.0), true, 0u8);

        const Y: PrependT = X.prepend(ITEM);
        assert_eq!(Y.get::<1>(), X.get::<0>());
        assert_eq!(Y.get::<2>(), X.get::<1>());
        assert_eq!(Y.get::<3>(), X.get::<2>());
        assert_eq!(Y.get::<0>(), ITEM);
        assert_eq!(Y.get_rank(), 4);
    }

    #[test]
    fn type_inference_works() {
        // The main thing here is that we don't need annotations anywhere
        let t1 = Tup2::unflatten((0.0f32, 0i8));
        let t2 = t1.get::<1>();
        let t3 = Tup3::new(false, true, 0.0);
        let t4 = Tup2::unflatten((t3, t2));
        let t5 = t4.flatten();
        let t6 = Tup2::unflatten(t5);
        let t7 = t6.append(t5);
        let t8 = t7.prepend(t1);
        assert_eq!(
            t8,
            Tup4::new(
                Tup2::new(0.0f32, 0i8),
                Tup3::new(false, true, 0.0),
                0i8,
                (Tup3::new(false, true, 0.0), 0i8)
            )
        );
    }

    #[test]
    fn test_refs_work() {
        let mut v = example();
        let y0 = v.get_ref::<0>();
        let y1 = v.get_ref::<1>();
        assert_eq!(*y0, 3);
        assert_eq!(*y1, Tup2::new(true, 3));
        assert_eq!(v.get::<2>(), 0);
        let y2 = v.get_mut::<2>();
        *y2 = 92;
        assert_eq!(v.get::<2>(), 92);
    }
}
