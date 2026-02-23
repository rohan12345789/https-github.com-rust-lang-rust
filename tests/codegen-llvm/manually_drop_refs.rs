// This test checks for absence of noalias and dereferenceable attributes on
// arguments wrapped in `ManuallyDrop`.
//
//@ compile-flags: -Copt-level=3 -Zmerge-functions=disabled
#![crate_type = "lib"]

use std::mem::ManuallyDrop;

// CHECK: define noundef nonnull ptr @f
// CHECK-NOT: noalias
// CHECK-NOT: dereferenceable
// CHECK-SAME: unnamed_addr
#[no_mangle]
pub fn f(x: ManuallyDrop<Box<u8>>) -> ManuallyDrop<Box<u8>> {
    x
}

// CHECK: define noundef nonnull align 1 ptr @g
// CHECK-NOT: noalias
// CHECK-NOT: dereferenceable
// CHECK-SAME: unnamed_addr
#[no_mangle]
pub fn g(x: ManuallyDrop<&u8>) -> ManuallyDrop<&u8> {
    x
}

// CHECK: define noundef nonnull align 1 ptr @h
// CHECK-NOT: noalias
// CHECK-NOT: dereferenceable
// CHECK-SAME: unnamed_addr
#[no_mangle]
pub fn h(x: ManuallyDrop<&mut u8>) -> ManuallyDrop<&mut u8> {
    x
}
