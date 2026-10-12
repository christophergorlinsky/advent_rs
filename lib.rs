#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(unused_assignments)]
#![allow(unused_mut)]
#![feature(c_variadic)]
#![feature(extern_types)]
#![feature(raw_ref_op)]

#[macro_use]
extern crate c2rust_bitfields;

pub mod src {
    pub mod actions;
    pub mod advent;
    pub mod c_shims;
    pub mod dungeon;
    pub mod dungeon_bridge;
    pub mod globals;
    pub mod init;
    pub mod misc;
    pub mod saveresume;
    pub mod score;
} // mod src
