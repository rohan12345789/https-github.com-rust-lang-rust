//@ compile-flags: -Znext-solver=globally
#![feature(generic_const_items, min_generic_const_args)]
#![feature(adt_const_params)]
#![allow(incomplete_features)]
#![allow(dead_code)]

trait Owner: NewTrait {
    #[type_const]
    const C<const N: u32>: u32;
    #[type_const]
    const K<const N: u32>: u32;
}

trait NewTrait {}

impl NewTrait for () {}

impl Owner for () {
    #[type_const]
    const C<const N: u32>: u32 = N;
    #[type_const]
    const K<const N: u32>: u32 = const { 99 + 1 };
}

fn take0<const N: u32>(_: impl Owner<C<N> = { N }>) {}
fn take1(_: impl Owner<K<99> = 100>) {}

#[derive(PartialEq, Eq, std::marker::ConstParamTy)]
enum Maybe<T> {
    Nothing,
    Just(T),
}

fn main() {
    take0::<128>(());
    take1(());
    //~^ ERROR type mismatch resolving `const { 99 + 1 } == 100`
}
