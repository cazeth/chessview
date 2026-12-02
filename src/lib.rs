//! A PGN viewer for the terminal.
//!
//! [`parser`] turns PGN text into moves, [`game`] replays them on a board, and
//! [`app`] draws the result with ratatui.

#![warn(clippy::pedantic)]
#![cfg_attr(not(test), deny(clippy::unwrap_used))]
#![deny(unsafe_code)]
#![warn(rust_2018_idioms)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::cast_sign_loss)]
#![allow(clippy::needless_range_loop)]
#![allow(clippy::must_use_candidate)]

pub mod action;
pub mod app;
pub mod game;
pub mod parser;

#[cfg(feature = "images")]
mod image_backend;

pub use app::run;
