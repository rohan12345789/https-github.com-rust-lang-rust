//@ aux-build:common.rs
//@ only-x86_64
//@ run-pass
//@ needs-unwind Asserting on contents of error message

#![allow(unused_features)]
#![feature(core_intrinsics, generic_assert)]

extern crate common;

fn main() {
  common::test!(
    let mut _nothing = ();
    [ 1 == 3 ] => "Assertion failed: 1 == 3"
  );
}
