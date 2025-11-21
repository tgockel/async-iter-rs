use crate::AsyncIterator;

pub trait IntoAsyncIter {
    type Item;
    type IntoAsyncIter: AsyncIterator<Item = Self::Item>;

    fn into_async_iter(self) -> Self::IntoAsyncIter;
}

impl<I> IntoAsyncIter for I
where
    I: AsyncIterator,
{
    type Item = I::Item;
    type IntoAsyncIter = I;

    fn into_async_iter(self) -> Self::IntoAsyncIter {
        self
    }
}
