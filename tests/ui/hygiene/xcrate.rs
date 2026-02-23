//@ edition:2015
//@ run-pass

//@ aux-build:xcrate.rs

#![allow(unused_features)]
#![feature(decl_macro)]

extern crate xcrate;

fn main() {
    xcrate::test!();
}
