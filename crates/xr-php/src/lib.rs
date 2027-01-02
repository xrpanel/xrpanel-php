//! The recipes of the PHP packages: what they say, where things are installed,
//! and the rules every recipe has to follow.
//!
//! The recipes are data, in TOML. There is one file for each PHP version, for
//! each extension, for each library we build and for each system, and one for
//! what every version has in common. A package is what comes out of crossing
//! them, so a correction is made in one place.

pub mod catalogue;
pub mod containerfile;
pub mod forbidden;
pub mod index;
pub mod index_build;
pub mod keys;
pub mod layout;
pub mod library;
pub mod numbers;
pub mod outside;
pub mod packages;
pub mod plan;
pub mod prebuilt;
pub mod problem;
pub mod recipe;
pub mod rules;
pub mod signature;
pub mod source;
pub mod spec;

pub use catalogue::Catalogue;
pub use problem::Problem;
