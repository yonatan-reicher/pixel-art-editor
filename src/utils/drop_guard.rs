//! This module implements an object that calls a function when dropped.
//!
//! ## Example
//!
//! ```
//! DropGuard::from()
//! ```

#[derive(Clone, Debug, derive_more::From)]
#[from(F)]
pub struct DropGuard<F: FnOnce()>(Option<F>);

impl<F: FnOnce()> DropGuard<F> {
    pub const fn new(f: F) -> Self {
        Self(Some(f))
    }
}

impl<F: FnOnce()> Drop for DropGuard<F> {
    fn drop(&mut self) {
        match self.0.take() {
            Some(f) => f(),
            None => {
                panic!("drop guards should not be dropped twice");
            }
        }
    }
}
