//! End-to-end tests: start the binary in a pty, press keys, check the screen.
//!
//! Each module covers one flow:
//!   opening    — first frame, ESC, error handling, library/book/welcome start-up
//!   navigation — Back/Forward between pages and within a book
//!   outline    — sidebar: open, navigate, Enter, `/` filter
//!   search     — in-book, scope cycling, far scope from cache
//!   feeds      — Feeds tab, unread, mark read/unread, :subscribe
//!   discussions— HN comments: fold, navigate (parent, next sibling)
//!   sources    — sources disabled: tab gone, :hn message
//!   which_key  — leader key → panel after delay
//!
//! The harness module contains the shared `Reader`, `TestHome`, and
//! `FixtureServer` types used by all tests.
//!
//! Not on Windows: there the reader's output never reaches the harness
//! through ConPTY (every screen stays empty), so the tests can't see it.

#![cfg(unix)]

mod harness;

mod cursor;
mod discussions;
mod downloads;
mod feeds;
mod navigation;
mod opening;
mod outline;
mod search;
mod sentinel;
mod sources;
mod sticky;
mod tabs;
mod which_key;
mod zen;
