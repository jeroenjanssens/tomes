//! tomes: read books made with Quarto in the terminal.
//!
//! The `tomes` binary reads any book. A program can also build a book in and
//! run the same reader with its own name: that's what
//! [dsatcl](https://pypi.org/project/dsatcl/) does for Data Science at the
//! Command Line.
//!
//! ```no_run
//! fn files(path: &str) -> Option<std::borrow::Cow<'static, [u8]>> {
//!     None // e.g. rust-embed's `Book::get(path).map(|f| f.data)`
//! }
//!
//! tomes::main(tomes::Profile {
//!     name: "mybook",
//!     version: "1.0.0",
//!     about: "Read My Book in your terminal",
//!     examples: "",
//!     companion: Some(tomes::Companion {
//!         key: "mybook",
//!         url: "https://mybook.example.com/",
//!         files,
//!         data_url: None,
//!         docker_image: None,
//!         toolbox_env: None,
//!     }),
//! });
//! ```

pub mod address;
mod app;
mod arxiv;
mod bidi;
mod book;
mod cache;
mod catalog;
mod cli;
mod clipboard;
mod cmdhelp;
mod config;
mod devdocs;
pub(crate) mod downloads;
mod env;
pub(crate) mod explore;
mod feed;
mod formats;
mod github;
pub(crate) mod helppage;
mod images;
mod info;
mod keys;
mod layout;
mod libpage;
mod library;
mod libsearch;
mod man;
#[cfg(feature = "math")]
mod mathjax;
pub(crate) mod migration;
mod model;
pub(crate) mod net;
mod news;
mod notes;
mod reader;
mod save;
mod schemes;
mod scopes;
mod search;
pub(crate) mod sentences;
mod source;
mod style;
pub(crate) mod tasks;
mod termpane;
mod theme;
mod tldr;
mod ui;
mod unimath;
pub(crate) mod welcome;
mod wikipedia;

#[cfg(test)]
mod tests;

pub use cli::{main, Companion, Profile};
