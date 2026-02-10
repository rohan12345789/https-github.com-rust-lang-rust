//@ revisions: wrong_arch only_packedstack need_softfloat with_softfloat
//@ compile-flags: -Zpacked-stack --crate-type=lib

//@ [wrong_arch] compile-flags: --target=x86_64-unknown-linux-gnu
//@ [wrong_arch] needs-llvm-components: x86

//@ [only_packedstack] compile-flags: --target=s390x-unknown-linux-gnu
//@ [only_packedstack] build-pass
//@ [only_packedstack] needs-llvm-components: systemz

//@ [need_softfloat] compile-flags: -Ctarget-feature=+backchain --target=s390x-unknown-linux-gnu
//@ [need_softfloat] check-fail
//@ [need_softfloat] needs-llvm-components: systemz

//@ [with_softfloat] compile-flags: -Ctarget-feature=+backchain
//@ [with_softfloat] compile-flags: --target=s390x-unknown-none-softfloat
//@ [with_softfloat] build-pass
//@ [with_softfloat] needs-llvm-components: systemz

//@ ignore-backends: gcc

#![feature(no_core)]
#![crate_type = "rlib"]
#![no_core]

//[wrong_arch]~? ERROR `-Zpacked-stack` is only supported on s390x
//[need_softfloat]~? WARN unstable feature specified for `-Ctarget-feature`: `backchain`
//[need_softfloat]~? ERROR packedstack with backchain needs softfloat
//[with_softfloat]~? WARN unstable feature specified for `-Ctarget-feature`: `backchain`
