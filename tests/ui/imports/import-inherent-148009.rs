//! Check that when the feature `import_trait_associated_functions` is enabled,
//! and one trys to import inherent associated items, the error message is
//! updated to reflect that only trait associated items can be imported.
//!
//! Regression test for <https://github.com/rust-lang/rust/issues/148009>.

//@ check-fail

#![feature(import_trait_associated_functions)]

pub struct TestStruct;

impl TestStruct {
    pub fn m1() {}
    pub const C1: usize = 0;
}

pub use self::TestStruct::{C1, m1};
//~^ ERROR unresolved import `self::TestStruct` [E0432]

pub union TestUnion {
    pub f: f32,
    pub i: i32,
}

impl TestUnion {
    pub fn m2() {}
    pub const C2: usize = 0;
}

pub use self::TestUnion::{C2, m2};
//~^ ERROR unresolved import `self::TestUnion` [E0432]

fn main() {}
