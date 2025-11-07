use crate::*;
#[test]
fn deep_modification_works() {
    let mut sh = ShapeTuple2::new(ShapeTuple2::new(C::<3>, D(4)), D(2));
    assert_eq!(sh.size(), 24);
    assert_eq!(sh.get::<0>().size(), 12);
    assert_eq!(sh.get::<1>().size(), 2);
    sh.get_mut::<1>().0 = 5;
    assert_eq!(sh.size(), 60);
    assert_eq!(sh.get::<0>().size(), 12);
    assert_eq!(sh.get::<1>().size(), 5);
    sh.get_mut::<0>().get_mut::<1>().0 = 5;
    assert_eq!(sh.size(), 75);
    assert_eq!(sh.get::<0>().size(), 15);
    assert_eq!(sh.get::<1>().size(), 5);

    let sh2 = sh.append(ShapeTuple2::new(C::<2>, D(2)));
    assert_eq!(sh2.size(), 300);
    assert_eq!(sh2.get::<0>().size(), 15);
    assert_eq!(sh2.get::<1>().size(), 5);
    assert_eq!(sh2.get::<2>().size(), 4);
}
