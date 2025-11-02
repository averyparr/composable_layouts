#[const_trait]
pub trait IntegralSize: Copy {
    fn size(&self) -> usize;
}

#[const_trait]
pub trait TupleGet<const N: usize> {
    type Elem;
    fn inner_get_ref(&self) -> &Self::Elem;
    fn inner_get_mut(&mut self) -> &mut Self::Elem;
    fn inner_get(self) -> Self::Elem;
}

#[const_trait]
pub trait Appendable<AppendedT> {
    type AfterAppendT;
    fn append(self, to_append: AppendedT) -> Self::AfterAppendT;
}

pub(crate) trait IsSame<U> {
    const VALUE: bool = false;
}
impl<T> IsSame<T> for T {
    const VALUE: bool = true;
}

pub(crate) struct Mod<const N: usize, const M: usize>;
impl<const N: usize, const M: usize> Mod<N, M> {
    pub(crate) const VALUE: usize = N % M;
}
