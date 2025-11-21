#![cfg_attr(not(feature = "std"), no_std)]
#![doc = include_str!("../README.md")]

mod async_iterator;
pub use async_iterator::AsyncIterator;

mod from_iter;
pub use from_iter::{FromIter, from_iter};

mod into_async_iterator;
pub use into_async_iterator::IntoAsyncIter;

pub(crate) mod prelude {
    pub(crate) use core::{
        iter::{IntoIterator, Iterator},
        marker::Unpin,
        panic::AssertUnwindSafe,
        pin::Pin,
        task::{Context, Poll},
    };

    #[cfg(feature = "std")]
    pub(crate) use std::boxed::Box;
}
