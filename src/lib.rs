//! # personal-std-rs
//!
//! A personal standard library for Rust WASM development.
//! This crate provides core utilities for DOM manipulation, reactivity,
//! networking, and component-based UI development.

pub mod component;
pub mod dom;
pub mod logging;
pub mod net;
pub mod prelude;
pub mod reactivity;

pub use prelude::*;
