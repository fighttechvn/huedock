//! What this build is called, from `brands/<name>/brand.toml`. Nothing else in the program knows.
//! Names that start with `W_` are for Windows: UTF-16 with a zero at the end.
include!(concat!(env!("OUT_DIR"), "/brand.rs"));

/// The project this one is made from, with its version at that time.
pub const MADE_FROM: &str = "Smooth 0.7.1";
pub const MADE_FROM_PAGE: &str = "https://github.com/fursonek/smooth";
