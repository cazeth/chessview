//! A PGN viewer for the terminal.
//!
//! [`parser`] turns PGN text into moves. [`game`] replays those moves on a
//! board. [`app`] draws the result with ratatui. [`action`] holds the move
//! representation the other three modules share.
//!
//! # Running the viewer
//!
//! Start the program with [`run`]. It reads the PGN file named on the command
//! line, or the single file in the OS data directory. It then shows the viewer
//! until the user quits.
//!
//! ```no_run
//! fn main() -> miette::Result<()> {
//!     chessview::run()
//! }
//! ```
//!
//! # Reading a PGN file
//!
//! [`parser::PgnParser::parse`] returns one [`parser::ParsedGame`] per game in
//! the text. [`game::GameState`] replays those moves one at a time.
//!
//! ```
//! use chessview::game::GameState;
//! use chessview::parser::PgnParser;
//!
//! let games = PgnParser::new().parse("1. e4 e5 2. Nf3")?;
//! let mut state = GameState::new();
//! for action in &games[0].actions {
//!     state.process_move(*action)?;
//! }
//! assert_eq!(state.to_ascii().lines().next(), Some("rnbqkbnr"));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Features
//!
//! `images` draws the pieces as real images through Sixel, Kitty, or iTerm2. A
//! terminal that supports none of these protocols shows the images as
//! half-blocks. The feature needs rustc 1.86 or later. Without the feature, the
//! pieces are block sprites.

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
