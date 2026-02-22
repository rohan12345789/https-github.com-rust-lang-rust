//@ pretty-compare-only
//@ pretty-mode:hir
//@ pp-exact:hir-delegation.pp

#![feature(fn_delegation)]
#![attr = LintAttribute {kind: Allow,
sub_attrs: [LintAttribute {lint_instances: [LintInstance {lint_name: "incomplete_features",
lint_index: 0, kind: NoTool}], attr_style: Inner, attr_index: 0}]}]
extern crate std;
#[attr = PreludeImport]
use ::std::prelude::rust_2015::*;

fn b<C>(e: C) { }

trait G {
    #[attr = Inline(Hint)]
    fn b(arg0: _) -> _ { b({ }) }
}

mod m {
    fn add(a: u32, b: u32) -> u32 { a + b }
}

#[attr = Inline(Hint)]
fn add(arg0: _, arg1: _) -> _ { m::add(arg0, arg1) }

fn main() { { let _ = add(1, 2); }; }
