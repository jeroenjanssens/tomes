//! Feed reader actions: marking items read/unread, refreshing feeds, and
//! toggling the hide-read filter.

use super::*;

impl App {
    /// Whether the current book is a feed (not a news site like HN)
    fn is_own_feed(&self) -> bool {
        self.book.source.key().starts_with(crate::feed::PREFIX)
            && crate::news::site_of(&self.book.source.key()[crate::feed::PREFIX.len()..]).is_none()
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
    /// memory: nothing is downloaded)
    pub(crate) fn reload_feed_with_state(&mut self) {
        let key = self.book.source.key();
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
        let st = self.state.books.entry(key).or_default();
        if !st.unread_marked.contains(&item_href) {
            st.unread_marked.push(item_href.clone());
        }
        self.state.save();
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
        if let Some(pos) = st.starred.iter().position(|s| s == &item_href) {
            st.starred.remove(pos);
            self.state.save();
            self.toast("Unstarred");
        } else {
            st.starred.push(item_href);
            self.state.save();
            self.toast("Starred");
        }
    }

    /// `gU`: mark the whole feed read, or unread if all items are already read
    pub(crate) fn mark_feed_read(&mut self) {
        if !self.is_own_feed() {
            self.toast("gU is for feeds");
            return;
        }
        let url = self.book.source.key()[crate::feed::PREFIX.len()..].to_string();
        let key = self.book.source.key();
        let Some(feed) = crate::feed::archived(&url) else {
            self.toast("No items cached yet");
            return;
        };
        let st = self.state.books.entry(key.clone()).or_default();
        // All items read = in visited and not in unread_marked
        let all_read = feed.items.iter().all(|it| {
            let id = crate::feed::page_id(&it.id);
            crate::feed::is_read(&id, &st.visited, &st.unread_marked)
        });
        if all_read {
            // Mark all unread: add all to unread_marked
            st.unread_marked.clear();
            for it in &feed.items {
                let id = crate::feed::page_id(&it.id);
                let href = format!("items/{id}.html");
                if !st.unread_marked.contains(&href) {
                    st.unread_marked.push(href);
                }
            }
            self.state.save();
            self.toast(format!("{} items marked unread", feed.items.len()));
        } else {
            // Mark all read: add all to visited, clear unread_marked
            st.unread_marked.clear();
            for it in &feed.items {
                let id = crate::feed::page_id(&it.id);
                let href = format!("items/{id}.html");
                if !st.visited.contains(&href) {
                    st.visited.push(href);
                }
            }
            self.state.save();
            let n = feed.items.len();
            self.toast(format!("{n} items marked read"));
        }
        self.reload_feed_with_state();
    }

    /// `ga`: mark all feeds read
    pub(crate) fn mark_all_feeds_read(&mut self) {
        let mut count = 0usize;
        // Collect all feed keys from state and library
        let mut feed_keys: Vec<String> =
            self.state.books.keys().filter(|k| k.starts_with(crate::feed::PREFIX)).cloned().collect();
        // Also include feeds from library that may not be in state yet
        for entry in crate::library::books().0.iter().filter(|e| e.format == Some(crate::library::Kind::Feed)) {
            let key = entry.location();
            if !feed_keys.contains(&key) {
                feed_keys.push(key);
            }
        }
        for key in &feed_keys {
            let url = &key[crate::feed::PREFIX.len()..];
            let Some(feed) = crate::feed::archived(url) else { continue };
            let st = self.state.books.entry(key.clone()).or_default();
            st.unread_marked.clear();
            for it in &feed.items {
                let id = crate::feed::page_id(&it.id);
                let href = format!("items/{id}.html");
                if !st.visited.contains(&href) {
                    st.visited.push(href);
                }
            }
            count += feed.items.len();
        }
        self.state.save();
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
            if !crate::news::site_of(&entry.url).is_some() {
                urls.push(entry.url.clone());
            }
        }
        // Also from state (feeds opened directly)
        for key in self.state.books.keys() {
            if let Some(url) = key.strip_prefix(crate::feed::PREFIX) {
                if !crate::news::site_of(url).is_some() && !urls.contains(&url.to_string()) {
                    urls.push(url.to_string());
                }
            }
        }
        if urls.is_empty() {
            self.toast("No feeds to refresh");
            return;
        }
        let n = urls.len();
        self.toast(format!("Refreshing {n} feed{}…", if n == 1 { "" } else { "s" }));
        // Spawn threads (at most 4 at once using a simple semaphore)
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let sem = std::sync::Arc::new(std::sync::Mutex::new(0u8));
            let mut handles = Vec::new();
            for url in urls {
                // Wait until fewer than 4 threads are running
                loop {
                    let count = *sem.lock().unwrap();
                    if count < 4 {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
                *sem.lock().unwrap() += 1;
                let sem2 = sem.clone();
                let tx2 = tx.clone();
                let u = url.clone();
                handles.push(std::thread::spawn(move || {
                    crate::feed::refresh_feed(&u);
                    *sem2.lock().unwrap() -= 1;
                    let _ = tx2.send(Msg::FeedRefreshed(u));
                }));
            }
            for h in handles {
                let _ = h.join();
            }
        });
    }

    /// `gh`: toggle hide-read in this feed
    pub(crate) fn toggle_hide_read(&mut self) {
        if !self.is_own_feed() {
            self.toast("gh is for feeds");
            return;
        }
        self.state.hide_read_feeds = !self.state.hide_read_feeds;
        self.state.save();
        let msg = if self.state.hide_read_feeds { "Hiding read items" } else { "Showing all items" };
        self.toast(msg);
        self.reload_feed_with_state();
    }
}

/// Mark a feed's items in a Feeds-tab context (for libpage key handling)
pub fn mark_feed_read_by_key(state: &mut crate::config::State, feed_key: &str) -> Option<String> {
    let url = feed_key.strip_prefix(crate::feed::PREFIX)?;
    let feed = crate::feed::archived(url)?;
    let st = state.books.entry(feed_key.to_string()).or_default();
    let all_read = feed.items.iter().all(|it| {
        let id = crate::feed::page_id(&it.id);
        crate::feed::is_read(&id, &st.visited, &st.unread_marked)
    });
    if all_read {
        st.unread_marked.clear();
        for it in &feed.items {
            let id = crate::feed::page_id(&it.id);
            let href = format!("items/{id}.html");
            if !st.unread_marked.contains(&href) {
                st.unread_marked.push(href);
            }
        }
        Some(format!("{} items marked unread", feed.items.len()))
    } else {
        st.unread_marked.clear();
        for it in &feed.items {
            let id = crate::feed::page_id(&it.id);
            let href = format!("items/{id}.html");
            if !st.visited.contains(&href) {
                st.visited.push(href);
            }
        }
        Some(format!("{} items marked read", feed.items.len()))
    }
}

/// Mark all feeds read; returns the number of items marked
pub fn mark_all_feeds_read_fn(state: &mut crate::config::State) -> usize {
    let mut feed_keys: Vec<String> =
        state.books.keys().filter(|k| k.starts_with(crate::feed::PREFIX)).cloned().collect();
    for entry in crate::library::books().0.iter().filter(|e| e.format == Some(crate::library::Kind::Feed)) {
        let key = entry.location();
        if !feed_keys.contains(&key) {
            feed_keys.push(key);
        }
    }
    let mut count = 0;
    for key in &feed_keys {
        let url = &key[crate::feed::PREFIX.len()..];
        let Some(feed) = crate::feed::archived(url) else { continue };
        let st = state.books.entry(key.clone()).or_default();
        st.unread_marked.clear();
        for it in &feed.items {
            let id = crate::feed::page_id(&it.id);
            let href = format!("items/{id}.html");
            if !st.visited.contains(&href) {
                st.visited.push(href);
            }
        }
        count += feed.items.len();
    }
    count
}
