//@ compile-flags: -Copt-level=3 -Z merge-functions=disabled
//@ needs-deterministic-layouts

#![crate_type = "lib"]

// Regression test for #152788: `size_of_val(p) == 0` should optimize to `false`
// for types whose statically-known prefix makes them clearly not ZSTs.
//
// This works because:
// 1. The `offset + unsized_size` addition has NUW+NSW, so LLVM knows
//    `unrounded_size >= offset`
// 2. An `llvm.assume` tells LLVM `aligned_size >= unrounded_size`
// 3. Together: `aligned_size >= unrounded_size >= offset > 0`

pub struct Foo<T: ?Sized>(pub [u32; 3], pub T);

// CHECK-LABEL: @size_of_val_dyn_not_zero
#[no_mangle]
pub fn size_of_val_dyn_not_zero(p: &Foo<dyn std::fmt::Debug>) -> bool {
    // CHECK: ret i1 false
    std::mem::size_of_val(p) == 0
}

// CHECK-LABEL: @size_of_val_slice_u8_not_zero
#[no_mangle]
pub fn size_of_val_slice_u8_not_zero(p: &Foo<[u8]>) -> bool {
    // CHECK: ret i1 false
    std::mem::size_of_val(p) == 0
}

// CHECK-LABEL: @size_of_val_slice_i32_not_zero
#[no_mangle]
pub fn size_of_val_slice_i32_not_zero(p: &Foo<[i32]>) -> bool {
    // CHECK: ret i1 false
    std::mem::size_of_val(p) == 0
}
