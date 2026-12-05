//! Background tasks: cancel tokens, task handles, and bounded spawning.
//!
//! Each job gets a [`Cancel`] token to check between steps (and while
//! reading HTTP chunks, via [`crate::net`]). A [`TaskHandle`] dropped or
//! cancelled sets the token; a job that finds its token set skips the send
//! so the result never arrives. At most one result per handle.
//!
//! # Usage
//!
//! ```ignore
//! let handle = tasks::spawn(move |cancel| {
//!     let data = net::get(url, &cancel)?;
//!     if cancel.is_cancelled() { return; }
//!     let _ = tx.send(Msg::Done(data));
//! });
//! // Dropping `handle` cancels the task (if still running)
//! ```

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

// Cancel token for the task running on the current thread.
// Set by spawn when the job starts; cleared when it returns.
// current_cancel reads it so blocking I/O helpers (like
// source::http_get) can check cancellation without an explicit parameter.
thread_local! {
    static CURRENT: RefCell<Option<Cancel>> = const { RefCell::new(None) };
}

/// Return the cancel token for the task on this thread, or a token that is
/// never cancelled when called from a non-task thread.
pub fn current_cancel() -> Cancel {
    CURRENT.with(|c| c.borrow().clone().unwrap_or_else(never_cancelled))
}

/// A token the job checks to know if it should stop.
///
/// Shared between the [`TaskHandle`] (which sets it on drop) and the job
/// (which reads it). Cheap to clone.
#[derive(Clone)]
pub struct Cancel {
    cancelled: Arc<AtomicBool>,
    /// Unique id assigned at spawn; available to the job for tagging messages
    pub id: u64,
}

impl Cancel {
    /// True if the task was cancelled (the handle was dropped or cancelled).
    #[inline]
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }
}

/// A handle to a running task.
///
/// Dropping or calling [`cancel`] sets the cancel token so the job stops
/// early and its result is not sent. The unique [`id`] is the same as
/// `Cancel::id` seen by the job; use it to tag result messages so stale ones
/// (arriving in the tiny window between a cancel check and the send) can be
/// discarded by the message handler.
pub struct TaskHandle {
    /// Unique id for matching result messages.
    pub id: u64,
    cancelled: Arc<AtomicBool>,
}

impl TaskHandle {
    /// Cancel the task (same effect as dropping the handle).
    #[allow(dead_code)]
    pub fn cancel(self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}

impl Drop for TaskHandle {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}

/// A cancel token that is never set; for callers that don't need cancel
/// support (e.g. `net::get` from blocking code that has no handle).
pub fn never_cancelled() -> Cancel {
    Cancel { cancelled: Arc::new(AtomicBool::new(false)), id: 0 }
}

/// Spawn a background task. Returns a [`TaskHandle`]; dropping it cancels
/// the task.
///
/// The job receives a [`Cancel`] token whose `id` matches `handle.id`.
/// Check `cancel.is_cancelled()` between steps and before sending the result.
pub fn spawn<F>(job: F) -> TaskHandle
where
    F: FnOnce(Cancel) + Send + 'static,
{
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let cancelled = Arc::new(AtomicBool::new(false));
    let token = Cancel { cancelled: cancelled.clone(), id };
    std::thread::spawn(move || {
        // Make the token available to any helper on this thread (e.g. http_get)
        // so they can stop without needing an explicit cancel parameter.
        CURRENT.with(|c| *c.borrow_mut() = Some(token.clone()));
        job(token);
        CURRENT.with(|c| *c.borrow_mut() = None);
    });
    TaskHandle { id, cancelled }
}
