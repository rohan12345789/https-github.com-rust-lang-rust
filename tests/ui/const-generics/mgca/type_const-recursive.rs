//@ revisions: current next
//@[next] compile-flags: -Znext-solver
//@ ignore-compare-mode-next-solver (explicit revisions)

#![expect(incomplete_features)]
#![feature(min_generic_const_args)]

type const A: u8 = A;
//[current]~^ ERROR: overflow normalizing the unevaluated constant `A` [E0275]
//[next]~^^ ERROR cycle detected when evaluating type-level constant

fn main() {}
