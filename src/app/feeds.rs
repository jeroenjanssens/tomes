//! Feed reader actions: marking items read/unread, refreshing feeds, and
//! toggling the hide-read filter.

use super::*;

impl App {
    /// Whether the current book is a feed (not a news site like HN)
    fn is_own_feed(&self) -> bool {
        let key = self.book.source.key();
        matches!(crate::address::Address::parse(&key).ok(), Some(crate::address::Address::Feed(url)) if crate::news::site_of(&url).is_none())
    }

    /// What you've read of a book (for a feed's list of items)
    pub(crate) fn read_state(&self, key: &str) -> crate::feed::ReadState {
        let st = self.state.books.get(key);
        crate::feed::ReadState {
            visited: st.map(|b| b.visited.clone()).unwrap_or_default(),
            unread_marked: st.map(|b| b.unread_marked.clone()).unwrap_or_default(),
            hide_read: self.state.hide_read_feeds,
        }
    }

    /// Show the feed again with what you've read now (its items are in
    /// memory: nothing is downloaded). Trims visited/unread_marked to the
    /// archive at the same time.
    pub(crate) fn reload_feed_with_state(&mut self) {
        let key = self.book.source.key();
        crate::feed::trim_feed_visited(&mut self.state, &key);
        self.book.source.set_read_state(self.read_state(&key));
        self.save_state();
        let location = self.state.books.get(&key).and_then(|b| b.location.clone()).unwrap_or(key);
        match Book::open(self.book.source.clone()) {
            Ok(book) => self.switch_book(book, &location, true),
            Err(e) => self.toast(format!("Can't show the feed again: {e}")),
        }
    }

    /// `gu`: mark the current feed item unread
    pub(crate) fn mark_item_unread(&mut self) {
        if !self.is_own_feed() {
            self.toast("gu is for feed items");
            return;
        }
        let href = &self.page.href;
        // Works on items/ and full/ (the item is the same)
        let item_href = if let Some(id) = href.strip_prefix("full/") {
            format!("items/{id}")
        } else if href.starts_with("items/") {
            href.clone()
        } else {
            self.toast("gu works on a feed item");
            return;
        };
        let key = self.book.source.key();
        self.state.books.entry(key).or_default().unread_marked.insert(item_href);
        self.state.mark_dirty();
        self.toast("Marked unread");
        self.reload_feed_with_state();
    }

    /// `g s`: star or unstar the current feed item
    pub(crate) fn toggle_star(&mut self) {
        if !self.is_own_feed() {
            self.toast("g s is for feed items");
            return;
        }
        let href = &self.page.href;
        let item_href = if let Some(id) = href.strip_prefix("full/") {
            format!("items/{id}")
        } else if href.starts_with("items/") {
            href.clone()
        } else {
            self.toast("g s works on a feed item");
            return;
        };
        let key = self.book.source.key();
        let st = self.state.books.entry(key).or_default();
        if st.starred.remove(&item_href) {
            self.state.mark_dirty();
            self.toast("Unstarred");
        } else {
            st.starred.insert(item_href);
            self.state.mark_dirty();
            self.toast("Starred");
        }
    }

    /// `gU`: mark the whole feed read, or unread if all items are already read
    pub(crate) fn mark_feed_read(&mut self) {
        if !self.is_own_feed() {
            self.toast("gU is for feeds");
            return;
        }
        let key = self.book.source.key();
        match crate::feed::toggle_feed_read(&mut self.state, &key) {
            Some(msg) => {
                self.state.mark_dirty();
                self.toast(msg);
                self.reload_feed_with_state();
            }
            None => self.toast("No items cached yet"),
        }
    }

    /// `ga`: mark all feeds read
    pub(crate) fn mark_all_feeds_read(&mut self) {
        let count = crate::feed::mark_all_feeds_read(&mut self.state);
        self.state.mark_dirty();
        self.toast(format!("All feeds marked read ({count} items)"));
        if self.is_own_feed() {
            self.reload_feed_with_state();
        }
    }

    /// `gR`: refresh all feeds in the background (threads, at most 4 at once)
    pub(crate) fn refresh_all_feeds(&mut self) {
        // Collect all feed URLs
        let mut urls: Vec<String> = Vec::new();
        for entry in crate::library::books().0.iter().filter(|e| e.format == Some(crate::library::Kind::Feed)) {
            if crate::news::site_of(&entry.url).is_none() {
                urls.push(entry.url.clone());
            }
        }
        // Also from state (feeds opened directly)
        for key in self.state.books.keys() {
            if let Ok(crate::address::Address::Feed(url)) = crate::address::Address::parse(key) {
                if crate::news::site_of(&url).is_none() && !urls.contains(&url) {
                    urls.push(url);
                }
            }
        }
        if urls.is_empty() {
            self.toast("No feeds to refresh");
            return;
        }
        let n = urls.len();
        self.toast(format!("Refreshing {n} feed{}…", if n == 1 { "" } else { "s" }));
        let _ = spawn_feed_refreshes(urls, self.tx.clone());
    }

    /// `gh`: toggle hide-read in this feed
    pub(crate) fn toggle_hide_read(&mut self) {
        if !self.is_own_feed() {
            self.toast("gh is for feeds");
            return;
        }
        self.state.hide_read_feeds = !self.state.hide_read_feeds;
        self.state.mark_dirty();
        let msg = if self.state.hide_read_feeds { "Hiding read items" } else { "Showing all items" };
        self.toast(msg);
        self.reload_feed_with_state();
    }
}

/// Spawn a fixed pool of 4 worker threads to refresh a list of feed URLs.
/// Each URL is sent via a channel; workers pick them up without busy-waiting.
/// A `Msg::FeedRefreshed(url)` is sent for each URL when done.
/// Does nothing if `urls` is empty. Returns a handle; dropping it cancels
/// workers before they start their next URL.
pub fn spawn_feed_refreshes(urls: Vec<String>, tx: std::sync::mpsc::Sender<Msg>) -> Option<crate::tasks::TaskHandle> {
    if urls.is_empty() {
        return None;
    }
    Some(crate::tasks::spawn(move |cancel| {
        let (work_tx, work_rx) = std::sync::mpsc::channel::<String>();
        let work_rx = std::sync::Arc::new(std::sync::Mutex::new(work_rx));
        let worker_count = 4.min(urls.len());
        let mut handles = Vec::with_capacity(worker_count);
        for _ in 0..worker_count {
            let rx = work_rx.clone();
            let tx2 = tx.clone();
            let cancel2 = cancel.clone();
            handles.push(std::thread::spawn(move || {
                while let Ok(url) = rx.lock().unwrap().recv() {
                    if cancel2.is_cancelled() {
                        break;
                    }
                    crate::feed::refresh_feed(&url);
                    if !cancel2.is_cancelled() {
                        let _ = tx2.send(Msg::FeedRefreshed(url));
                    }
                }
            }));
        }
        for url in urls {
            let _ = work_tx.send(url);
        }
        drop(work_tx); // close so workers exit after draining
        for h in handles {
            let _ = h.join();
        }
    }))
}
