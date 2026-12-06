use super::*;

impl App {
    // ---------------------------------------------------------------- messages

    pub fn on_msg(&mut self, msg: Msg) {
        match msg {
            Msg::Key(k) => {
                self.on_key(k);
                self.end_preview();
            }
            Msg::Mouse(m) => {
                self.on_mouse(m);
                self.end_preview();
            }
            Msg::Paste(s) => {
                if let Some(rest) = s.strip_prefix("\u{0}send:") {
                    let run = rest.starts_with('1');
                    let text = &rest[2..];
                    if let Some(t) = self.term.as_mut() {
                        t.send_text(text, run);
                    }
                    return;
                }
                match &mut self.mode {
                    Mode::Search { input, .. } | Mode::Command { input } => input.push_str(&s.replace('\n', " ")),
                    Mode::Picker(p) => {
                        p.input.push_str(&s.replace('\n', " "));
                        self.update_search();
                    }
                    Mode::Library(lib) => {
                        lib.typing = true;
                        lib.query.push_str(s.trim());
                    }
                    _ => {
                        if self.focus == Focus::Terminal {
                            if let Some(t) = self.term.as_mut() {
                                t.paste(&s);
                            }
                        }
                    }
                }
            }
            Msg::Resize => {}
            Msg::Page(gen, p) => {
                if gen != self.book_gen {
                    return;
                }
                self.total_pages_loaded += 1;
                if self.book.add_palettes(&p) {
                    self.theme.set_palettes(&self.book.info.palettes);
                }
                let label = self.book.label(&p.href);
                self.index.add(&p, &label);
                self.page_words.insert(p.href.clone(), words_of(&p));
                let href = p.href.clone();
                self.book.parsed.entry(href.clone()).or_insert(p);
                if self.outline.book_kind.is_some() {
                    if let Some(page) = self.book.parsed.get(&href).cloned() {
                        self.add_page_to_book_kind(&page);
                    }
                }
                if matches!(&self.mode, Mode::Picker(pk) if matches!(pk.kind, PickerKind::Search { .. })) {
                    self.update_search();
                }
            }
            Msg::Cover(key, img) => self.covers.on_fetched(key, img),
            Msg::Catalog(query, found) => {
                if let Mode::Library(lib) = &mut self.mode {
                    let n = found.len();
                    lib.add_catalog(&query, found);
                    self.toast(match n {
                        0 => format!("Nothing for {query:?} in Project Gutenberg or Standard Ebooks"),
                        n => format!("{n} books for {query:?} from Project Gutenberg and Standard Ebooks"),
                    });
                }
            }
            Msg::LibIndexed(indexed) => {
                self.lib_done += 1;
                if let Some(b) = indexed {
                    self.lib_index.push(*b);
                }
                if matches!(&self.mode, Mode::Picker(pk) if matches!(pk.kind, PickerKind::Search { .. })) {
                    let keep = if let Mode::Picker(p) = &self.mode { p.selected } else { 0 };
                    self.update_search();
                    if let Mode::Picker(p) = &mut self.mode {
                        p.selected = keep.min(p.items.len().saturating_sub(1));
                    }
                }
            }
            Msg::Image(ImageMsg::Decoded(gen, src, img)) => {
                if src.starts_with("math:") {
                    if img.is_none() && !self.math_failed {
                        self.math_failed = true;
                        self.toast("Some math can't be drawn here: it's shown as TeX");
                    }
                    // Its size is known now
                    self.layout_dirty = true;
                }
                self.images.on_decoded(gen, src, img);
            }
            Msg::BookOpened(id, location, result) => self.book_opened(id, location, result),
            Msg::PageOpened(id, result) => self.page_opened(id, result),
            Msg::DocsCatalog => {
                let key = self.book.source.key();
                if let Mode::Library(lib) = &mut self.mode {
                    lib.reload_docs(&self.state, &key);
                }
            }
            Msg::Found(scope, query, hits) => {
                // A far scope returned results. Accept only if the picker is
                // still open at the same scope and query.
                let accept = if let Mode::Picker(p) = &self.mode {
                    if let PickerKind::Search { scope: cur_scope } = p.kind {
                        cur_scope == scope && p.input.trim() == query.trim()
                    } else {
                        false
                    }
                } else {
                    false
                };
                if accept {
                    if let Mode::Picker(p) = &mut self.mode {
                        let keep = p.selected;
                        p.items = hits;
                        p.selected = keep.min(p.items.len().saturating_sub(1));
                    }
                }
            }
            Msg::DownloadProgress(key, title, done, total) => {
                // Update the status toast while downloading; drop the toast
                // when done or failed so the completion message takes over.
                // Only show if this book is still being downloaded.
                if self.download_handles.contains_key(&key) {
                    self.toast(format!("Downloading {title} · {done} of {total} pages"));
                }
            }
            Msg::DownloadDone(key, title) => {
                self.download_handles.remove(&key);
                self.toast(format!("Downloaded {title}"));
            }
            Msg::DownloadFailed(key, title, err) => {
                self.download_handles.remove(&key);
                self.toast(format!("Downloading {title}: {err}"));
            }
            Msg::DownloadRefreshed(key) => {
                self.download_handles.remove(&key);
            }
            Msg::FeedRefreshed(url) => {
                // Update the unread count for this feed in the library
                let key = crate::address::Address::Feed(url.clone()).to_string();
                // Trim visited/unread_marked to items still in the archive
                crate::feed::trim_feed_visited(&mut self.state, &key);
                if let Mode::Library(lib) = &mut self.mode {
                    let book_key = self.book.source.key();
                    lib.update_feed_progress(&url, &self.state, &book_key);
                }
                // The feed you're reading: say so (fetching it again here
                // would interrupt you, and download it twice)
                if self.book.source.key() == key {
                    self.toast("This feed has new items: gr shows them");
                }
            }
            Msg::ExploreStories(stories) => {
                self.explore_stories = stories;
                // If currently on the Explore page, rebuild it in-place so
                // the stories appear without a full reload.
                if self.book.source.key() == crate::explore::KEY {
                    let src = crate::explore::ExploreSource::new(&self.state, self.explore_stories.clone());
                    let new_page = src.build_page();
                    self.page = Arc::new(new_page);
                    self.layout_dirty = true;
                }
            }
            Msg::Pty(PtyMsg::Output(b)) => {
                if let Some(t) = self.term.as_mut() {
                    t.feed(&b);
                }
            }
            Msg::Pty(PtyMsg::Exited) => {
                if let Some(t) = self.term.as_mut() {
                    t.exited = true;
                    t.check_exit();
                }
                if self.focus == Focus::Terminal {
                    self.focus = Focus::Text;
                }
                self.term_visible = false;
                self.toast("The terminal exited");
            }
        }
    }
}
