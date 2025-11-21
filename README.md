# `async-iter`

An asynchronous iterator with an identical API to the Rust Standard Library's
[`std::async_iter`](https://doc.rust-lang.org/stable/std/async_iter/index.html) module.
It is a drop-in replacement for `std::async_iter` without requiring `#![feature(async_iterator)]` on
a nightly build.
If you are implementing a library that exposes an `AsyncIterator` interface and want one that will
work without nightly, this crate could be useful.
For complete documentation, see the Standard Library.
