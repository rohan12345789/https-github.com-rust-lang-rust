//@ compile-flags: --emit=link

// Regression test for https://github.com/rust-lang/rust/issues/152653

#![feature(min_generic_const_args)]
#![expect(incomplete_features)]

type const CONST: usize = 1_i32;
//~^ ERROR mismatched types

fn main() {
    CONST;
}
