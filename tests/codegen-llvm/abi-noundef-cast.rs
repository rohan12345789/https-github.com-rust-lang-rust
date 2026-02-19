// Verify that `PassMode::Cast` arguments/returns in the Rust ABI carry `noundef`
// when the original layout provably contains no uninit bytes.
// See <https://github.com/rust-lang/rust/issues/123183>.

//@ compile-flags: -Copt-level=3 -C no-prepopulate-passes
//@ only-64bit

#![crate_type = "lib"]

use std::mem::MaybeUninit;

// CHECK-LABEL: @arg_array_u32x2(
// CHECK-SAME: i64 noundef
#[no_mangle]
pub fn arg_array_u32x2(v: [u32; 2]) -> u32 {
    v[0]
}

// CHECK-LABEL: @arg_array_u8x4(
// CHECK-SAME: i32 noundef
#[no_mangle]
pub fn arg_array_u8x4(v: [u8; 4]) -> u8 {
    v[0]
}

// CHECK-LABEL: @arg_array_u64x1(
// CHECK-SAME: i64 noundef
#[no_mangle]
pub fn arg_array_u64x1(v: [u64; 1]) -> u64 {
    v[0]
}

// CHECK-LABEL: @arg_array_u16x4(
// CHECK-SAME: i64 noundef
#[no_mangle]
pub fn arg_array_u16x4(v: [u16; 4]) -> u16 {
    v[0]
}

// CHECK-LABEL: @arg_array_u8x8(
// CHECK-SAME: i64 noundef
#[no_mangle]
pub fn arg_array_u8x8(v: [u8; 8]) -> u8 {
    v[0]
}

// Nested arrays recurse into the element layout.
// CHECK-LABEL: @arg_nested_array(
// CHECK-SAME: i64 noundef
#[no_mangle]
pub fn arg_nested_array(v: [[u8; 2]; 4]) -> u8 {
    v[0][0]
}

// CHECK-LABEL: @arg_array_bool(
// CHECK-SAME: i64 noundef
#[no_mangle]
pub fn arg_array_bool(v: [bool; 8]) -> bool {
    v[0]
}

// CHECK-LABEL: @arg_array_u32x1(
// CHECK-SAME: i32 noundef
#[no_mangle]
pub fn arg_array_u32x1(v: [u32; 1]) -> u32 {
    v[0]
}

// Return values also go through Cast.
// CHECK: define noundef i64 @ret_array_u32x2(
#[no_mangle]
pub fn ret_array_u32x2(x: u32, y: u32) -> [u32; 2] {
    [x, y]
}

struct Wrapper([u32; 2]);

// CHECK-LABEL: @arg_newtype_wrapper(
// CHECK-SAME: i64 noundef
#[no_mangle]
pub fn arg_newtype_wrapper(v: Wrapper) -> u32 {
    (v.0)[0]
}

struct DeepWrapper(Wrapper);

// CHECK-LABEL: @arg_deep_wrapper(
// CHECK-SAME: i64 noundef
#[no_mangle]
pub fn arg_deep_wrapper(v: DeepWrapper) -> u32 {
    ((v.0).0)[0]
}

#[repr(transparent)]
struct TransparentWrapper([u8; 8]);

// CHECK-LABEL: @arg_transparent_wrapper(
// CHECK-SAME: i64 noundef
#[no_mangle]
pub fn arg_transparent_wrapper(v: TransparentWrapper) -> u8 {
    (v.0)[0]
}

#[repr(C)]
struct ReprCWrapper([u8; 4]);

// CHECK-LABEL: @arg_repr_c_wrapper(
// CHECK-SAME: i32 noundef
#[no_mangle]
pub fn arg_repr_c_wrapper(v: ReprCWrapper) -> u8 {
    (v.0)[0]
}

struct FourU16(u16, u16, u16, u16);

// CHECK-LABEL: @arg_four_u16(
// CHECK-SAME: i64 noundef
#[no_mangle]
pub fn arg_four_u16(v: FourU16) -> u16 {
    v.0
}

struct FourU8 {
    a: u8,
    b: u8,
    c: u8,
    d: u8,
}

// CHECK-LABEL: @arg_four_u8(
// CHECK-SAME: i32 noundef
#[no_mangle]
pub fn arg_four_u8(v: FourU8) -> u8 {
    v.a
}

struct ContainsScalarPair {
    a: (u16, u16),
    b: u32,
}

// CHECK-LABEL: @arg_contains_scalar_pair(
// CHECK-SAME: i64 noundef
#[no_mangle]
pub fn arg_contains_scalar_pair(v: ContainsScalarPair) -> u32 {
    v.b
}

enum SingleVariant {
    Only([u32; 2]),
}

// CHECK-LABEL: @arg_single_variant_enum(
// CHECK-SAME: i64 noundef
#[no_mangle]
pub fn arg_single_variant_enum(v: SingleVariant) -> u32 {
    match v {
        SingleVariant::Only(a) => a[0],
    }
}

// CHECK-LABEL: @arg_maybeuninit_u8x8(
// CHECK-SAME: i64 %
#[no_mangle]
pub fn arg_maybeuninit_u8x8(v: [MaybeUninit<u8>; 8]) -> MaybeUninit<u8> {
    v[0]
}

#[repr(C)]
struct HasPadding {
    x: u32,
    y: u16,
    z: u8,
}

// CHECK-LABEL: @arg_struct_with_padding(
// CHECK-SAME: i64 %
#[no_mangle]
pub fn arg_struct_with_padding(v: HasPadding) -> u32 {
    v.x
}
