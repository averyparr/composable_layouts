#[cfg(test)]
mod test {
    use crate::*;

    #[test]
    fn test_mul() {
        const M: usize = 4;
        const N: usize = 5;
        fn require_same<T>(_: T, _: T) {}
        require_same(C::<M> * C::<N>, C::<{ M * N }>)
    }

    #[test]
    fn test_add() {
        const M: usize = 4;
        const N: usize = 5;
        fn require_same<T>(_: T, _: T) {}
        require_same(C::<M> + C::<N>, C::<{ M + N }>);

        let v = C::<M>;
        let y = C::<N>;
        let z = v + y;

        require_same(z, C::<9>);
    }

    #[test]
    fn test_div() {
        const M: usize = 10;
        const N: usize = 5;
        fn require_same<T>(_: T, _: T) {}
        require_same(C::<M> / C::<N>, C::<{ M / N }>);
    }

    #[test]
    #[should_panic(expected = "5 not divisible by 3")]
    fn test_division_checks() {
        let _ = C::<5> / D(3);
    }
}
