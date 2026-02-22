#![attr = LintAttribute {kind: Allow,
sub_attrs: [LintAttribute {lint_instances: [LintInstance {lint_name: "unused_imports",
original_name: "unused", lint_index: 0, kind: NoTool},
LintInstance {lint_name: "unused_variables", original_name: "unused",
lint_index: 0, kind: NoTool}, LintInstance {lint_name: "unused_visibilities",
original_name: "unused", lint_index: 0, kind: NoTool},
LintInstance {lint_name: "unused_assignments", original_name: "unused",
lint_index: 0, kind: NoTool}, LintInstance {lint_name: "dead_code",
original_name: "unused", lint_index: 0, kind: NoTool},
LintInstance {lint_name: "unused_mut", original_name: "unused", lint_index: 0,
kind: NoTool}, LintInstance {lint_name: "unreachable_code",
original_name: "unused", lint_index: 0, kind: NoTool},
LintInstance {lint_name: "unreachable_patterns", original_name: "unused",
lint_index: 0, kind: NoTool}, LintInstance {lint_name: "unused_must_use",
original_name: "unused", lint_index: 0, kind: NoTool},
LintInstance {lint_name: "unused_unsafe", original_name: "unused",
lint_index: 0, kind: NoTool}, LintInstance {lint_name: "path_statements",
original_name: "unused", lint_index: 0, kind: NoTool},
LintInstance {lint_name: "unused_attributes", original_name: "unused",
lint_index: 0, kind: NoTool}, LintInstance {lint_name: "unused_macros",
original_name: "unused", lint_index: 0, kind: NoTool},
LintInstance {lint_name: "unused_macro_rules", original_name: "unused",
lint_index: 0, kind: NoTool}, LintInstance {lint_name: "unused_allocation",
original_name: "unused", lint_index: 0, kind: NoTool},
LintInstance {lint_name: "unused_doc_comments", original_name: "unused",
lint_index: 0, kind: NoTool}, LintInstance {lint_name: "unused_extern_crates",
original_name: "unused", lint_index: 0, kind: NoTool},
LintInstance {lint_name: "unused_features", original_name: "unused",
lint_index: 0, kind: NoTool}, LintInstance {lint_name: "unused_labels",
original_name: "unused", lint_index: 0, kind: NoTool},
LintInstance {lint_name: "unused_parens", original_name: "unused",
lint_index: 0, kind: NoTool}, LintInstance {lint_name: "unused_braces",
original_name: "unused", lint_index: 0, kind: NoTool},
LintInstance {lint_name: "redundant_semicolons", original_name: "unused",
lint_index: 0, kind: NoTool}, LintInstance {lint_name: "map_unit_fn",
original_name: "unused", lint_index: 0, kind: NoTool}], attr_style: Inner,
attr_index: 0}]}]
extern crate std;
#[attr = PreludeImport]
use ::std::prelude::rust_2015::*;
//@ pretty-compare-only
//@ pretty-mode:hir
//@ pp-exact:hir-lifetimes.pp

// This tests the pretty-printing of lifetimes in lots of ways.


struct Foo<'a> {
    x: &'a u32,
}

impl <'a> Foo<'a> {
    fn f<'b>(x: &'b u32) { }
}

impl  Foo<'_> {
    fn a(x: &'_ u32) { }

    fn b(x: &'_ u32) { }

    fn c(x: &'_ u32, y: &'static u32) { }

    // FIXME: `'a` before `self` is omitted
    fn d<'a>(&self, x: &'a u32) { }

    // FIXME: impl Traits printed as just `/*impl Trait*/`, ugh
    fn iter1<'a>(&self) -> /*impl Trait*/ { Range { start: 0, end: 1 } }

    fn iter2(&self) -> /*impl Trait*/ { Range { start: 0, end: 1 } }
}

fn a(x: Foo<'_>) { }

fn b<'a>(x: Foo<'a>) { }

struct Bar<'a, 'b, 'c, T> {
    x: &'a u32,
    y: &'b &'c u32,
    z: T,
}

fn f1<'a, 'b, T>(x: Bar<'a, 'b, '_, T>) { }

fn f2(x: Bar<'_, '_, '_, u32>) { }

trait MyTrait<'a, 'b> {
    fn f(&self, x: Foo<'a>, y: Foo<'b>);
}

impl <'a, 'b, 'c, T> MyTrait<'a, 'b> for Bar<'a, 'b, 'c, T> {
    fn f(&self, x: Foo<'a>, y: Foo<'b>) { }
}

fn g(x: &'_ dyn for<'a, 'b> MyTrait<'a, 'b>) { }

trait Blah { }

type T<'a> = dyn Blah + 'a;

type Q<'a> = dyn MyTrait<'a, 'a> + 'a;

fn h<'b, F>(f: F, y: Foo<'b>) where F: for<'d> MyTrait<'d, 'b> { }

// FIXME(?): attr printing is weird
#[attr = Repr {reprs: [ReprC]}]
struct S<'a>(&'a u32);

extern "C" {
    unsafe fn g1(s: S<'_>);
    unsafe fn g2(s: S<'_>);
    unsafe fn g3<'a>(s: S<'a>);
}

struct St<'a> {
    x: &'a u32,
}

fn f() { { let _ = St { x: &0 }; }; { let _ = St { x: &0 }; }; }

struct Name<'a>(&'a str);

const A: Name<'_> = Name("a");
const B: &'_ str = "";
static C: &'_ str = "";
static D: &'static str = "";

fn tr(_: Box<dyn Blah>) { }

fn main() { }
