//@ compile-flags: -Znext-solver=globally
#![feature(generic_const_items, min_generic_const_args)]
#![allow(incomplete_features)]

trait Owner {
    type const C<const N: u32>: u32;
    //~^ ERROR cycle detected when evaluating type-level constant
}

impl Owner for () {
    type const C<const N: u32>: u32 = { <() as Owner>::C::<N> };
}

type Arr = [u8; <() as Owner>::C::<0>];

fn main() {}
