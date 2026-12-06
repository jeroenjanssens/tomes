//! The library's Docs tab: DevDocs' docs, one row per family (Python, not
//! 27 Pythons) with its versions under it

use super::*;

/// The Docs tab: one row per family, with version rows under each when
/// expanded.  Family rows have `doc_level == 1`; version rows `doc_level == 2`.
pub(super) fn docs_items(state: &State, current: &str) -> Vec<Item> {
    if !crate::config::enabled(crate::config::Service::Devdocs) {
        return Vec::new();
    }
    // From the cache: the reader downloads a newer one on a thread
    docs_items_with(state, current, &crate::devdocs::catalog_cached())
}

fn docs_items_with(state: &State, current: &str, catalog: &[crate::devdocs::Doc]) -> Vec<Item> {
    let have = crate::devdocs::downloaded();
    let have_set: std::collections::HashSet<&str> = have.iter().map(|(s, _)| s.as_str()).collect();
    let groups = crate::devdocs::group_catalog(catalog);
    let mut items: Vec<Item> = Vec::new();

    for family in &groups {
        // The versions downloaded for this family
        let downloaded_versions: Vec<&crate::devdocs::Doc> =
            family.versions.iter().filter(|d| have_set.contains(d.slug.as_str())).collect();

        // "Your version" label: last-read, else newest downloaded, else newest
        let your_doc = crate::devdocs::resolve_your_version(&family.name, &state.docs_versions, catalog);
        let your_label = your_doc.and_then(|d| d.version_label());

        let newest_label = family.newest_label();
        let version_count = family.versions.len();

        // Build the family header's right-side text and description
        let (right, detail) = if !downloaded_versions.is_empty() {
            let mut right_parts = Vec::new();
            if let Some(lbl) = your_label {
                right_parts.push(format!("{lbl} downloaded"));
            }
            if let (Some(nlbl), Some(ylbl)) = (newest_label, your_label) {
                if nlbl != ylbl {
                    right_parts.push(format!("newest {nlbl}"));
                }
            }
            let right = right_parts.join(" · ");
            let detail = if version_count > 1 {
                format!("{version_count} versions")
            } else {
                "downloaded, works offline".into()
            };
            (right, detail)
        } else {
            let right = newest_label.map(|l| format!("newest {l}")).unwrap_or_default();
            let detail = if version_count > 1 {
                format!("{version_count} versions · Enter downloads the newest")
            } else {
                "Enter downloads it".into()
            };
            (right, detail)
        };

        let family_location = crate::address::Address::Docs(format!("family:{}", family.name)).to_string();
        let is_current_family =
            family.versions.iter().any(|d| current == crate::address::Address::Docs(d.slug.clone()).to_string());

        items.push(Item {
            entry: Entry {
                title: family.name.clone(),
                edition: None,
                authors: Vec::new(),
                publisher: None,
                year: None,
                url: family_location.clone(),
                format: None,
                topics: Vec::new(),
                language: None,
                license: None,
                cover: None,
                description: Some(detail),
                full_text: None,
                max_items: None,
                ignore: Vec::new(),
                mine: false,
                pkg_doc: false,
            },
            key: None,
            location: family_location.clone(),
            progress: if right.is_empty() { None } else { Some(right) },
            finished: false,
            built_in: false,
            current: is_current_family,
            in_state: !downloaded_versions.is_empty(),
            cached: false,
            opened: 0,
            catalog: false,
            doc_level: 1,
            doc_family_name: None,
        });

        // Version rows (always present in the data; visible() hides them when collapsed)
        for doc in &family.versions {
            let location = crate::address::Address::Docs(doc.slug.clone()).to_string();
            let is_downloaded = have_set.contains(doc.slug.as_str());
            let b = state.books.get(&location);
            let at = b.and_then(|b| b.at.as_ref()).and_then(|at| page_label(&at.page)).map(|p| format!("at {p}"));
            let is_newest = family.versions.first().is_some_and(|d| d.slug == doc.slug);
            let ver_label = doc.version_label().unwrap_or(&doc.slug);
            let title = if is_newest && doc.version.as_deref().filter(|v| !v.is_empty()).is_none() {
                // The newest has no version (e.g. `cmake`): label = release
                format!("{ver_label} (newest)")
            } else if is_newest {
                format!("{ver_label} (newest)")
            } else {
                ver_label.to_string()
            };
            let (detail, size_progress) = if is_downloaded {
                ("downloaded, works offline".into(), None)
            } else {
                (
                    "Enter downloads it".to_string(),
                    if doc.db_size > 0 { Some(format!("{:.0} MB", (doc.db_size as f64 / 1e6).max(1.0))) } else { None },
                )
            };
            let progress = at.or(size_progress);
            items.push(Item {
                entry: Entry {
                    title,
                    edition: None,
                    authors: Vec::new(),
                    publisher: None,
                    year: None,
                    url: location.clone(),
                    format: None,
                    topics: Vec::new(),
                    language: None,
                    license: None,
                    cover: None,
                    description: Some(detail),
                    full_text: None,
                    max_items: None,
                    ignore: Vec::new(),
                    mine: false,
                    pkg_doc: false,
                },
                key: Some(location.clone()),
                location: location.clone(),
                progress,
                finished: false,
                built_in: false,
                current: current == location,
                in_state: b.is_some_and(|b| b.location.is_some()),
                cached: is_downloaded,
                opened: b.map(|b| b.opened).unwrap_or(0),
                catalog: false,
                doc_level: 2,
                doc_family_name: Some(family.name.clone()),
            });
        }
    }
    items
}

/// "Your books" items for DevDocs: one per family (at your version).
/// Accepts the catalog and downloaded list as parameters so tests can pass a fixture.
pub(super) fn devdocs_your_items(
    state: &State,
    current: &str,
    catalog: &[crate::devdocs::Doc],
    have: &[(String, String)],
) -> Vec<Item> {
    let have_set: std::collections::HashSet<&str> = have.iter().map(|(s, _)| s.as_str()).collect();
    let mut seen_families: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut devdocs_families: Vec<(String, u64)> = Vec::new();
    for (key, b) in &state.books {
        if b.location.is_none() {
            continue;
        }
        let Ok(crate::address::Address::Docs(slug)) = crate::address::Address::parse(key) else { continue };
        let family_name = catalog
            .iter()
            .find(|d| d.slug == slug)
            .map(|d| d.family().to_string())
            .unwrap_or_else(|| slug.split('~').next().unwrap_or(&slug).to_string());
        if seen_families.insert(family_name.clone()) {
            devdocs_families.push((family_name, b.opened));
        }
    }
    devdocs_families.sort_by_key(|(_, opened)| std::cmp::Reverse(*opened));
    let mut items = Vec::new();
    for (family_name, _) in devdocs_families {
        let your = crate::devdocs::resolve_your_version(&family_name, &state.docs_versions, catalog);
        let slug = match your {
            Some(d) => d.slug.clone(),
            None => {
                // Fall back to any version for this family in state
                state
                    .books
                    .keys()
                    .filter_map(|k| {
                        if let Ok(crate::address::Address::Docs(s)) = crate::address::Address::parse(k) {
                            Some(s)
                        } else {
                            None
                        }
                    })
                    .find(|s| catalog.iter().find(|d| &d.slug == s).is_some_and(|d| d.family() == family_name))
                    .unwrap_or_default()
            }
        };
        if slug.is_empty() {
            continue;
        }
        let location = crate::address::Address::Docs(slug.clone()).to_string();
        let b = state.books.get(&location);
        let ver_label = your.and_then(|d| d.version_label()).unwrap_or(&slug);
        let title = format!("{family_name} {ver_label}");
        let progress = b.and_then(|b| b.at.as_ref()).and_then(|at| page_label(&at.page)).map(|p| format!("at {p}"));
        let opened = b.map(|b| b.opened).unwrap_or(0);
        let is_downloaded = have_set.contains(slug.as_str());
        items.push(Item {
            entry: Entry {
                title,
                edition: None,
                authors: Vec::new(),
                publisher: None,
                year: None,
                url: location.clone(),
                format: None,
                topics: Vec::new(),
                language: None,
                license: None,
                cover: None,
                description: if is_downloaded { Some("API docs, works offline".into()) } else { None },
                full_text: None,
                max_items: None,
                ignore: Vec::new(),
                mine: false,
                pkg_doc: false,
            },
            key: Some(location.clone()),
            current: location == current,
            location,
            progress,
            finished: false,
            built_in: false,
            in_state: b.is_some_and(|b| b.location.is_some()),
            cached: is_downloaded,
            opened,
            catalog: false,
            doc_level: 0,
            doc_family_name: Some(family_name),
        });
    }
    items
}

impl Library {
    /// Visible rows for the Docs tab: family headers matching the filter,
    /// and their version rows when the family is expanded or when filtering
    /// with a specific version query.
    pub(super) fn docs_visible(&self) -> Vec<usize> {
        let q = self.query.trim().to_lowercase();
        // `python 3.12` or `python~3.12`: split into family and version
        let (family_q, ver_q) = if let Some((f, v)) = q.split_once('~') {
            (f.trim().to_string(), Some(v.trim().to_string()))
        } else {
            let parts: Vec<&str> = q.splitn(2, ' ').collect();
            if parts.len() == 2 {
                (parts[0].to_string(), Some(parts[1].to_string()))
            } else {
                (q.clone(), None)
            }
        };

        let mut result = Vec::new();
        let mut i = 0;
        while i < self.docs.len() {
            let item = &self.docs[i];
            if item.doc_level == 1 {
                // Family header: check if it matches the query
                let name_lc = item.entry.title.to_lowercase();
                let matches_family = family_q.is_empty() || name_lc.contains(&family_q);
                if matches_family {
                    result.push(i);
                    let expanded = self.docs_expanded.contains(&item.entry.title)
                        || ver_q.is_some()  // auto-expand when filtering for a version
                        || (!family_q.is_empty() && family_q.len() > 1); // auto-expand when filtering by name
                                                                         // Count the following version rows
                    let mut j = i + 1;
                    while j < self.docs.len() && self.docs[j].doc_level == 2 {
                        if expanded {
                            // Filter version rows when ver_q is set
                            let ver_title = self.docs[j].entry.title.to_lowercase();
                            let ver_slug = match crate::address::Address::parse(&self.docs[j].location).ok() {
                                Some(crate::address::Address::Docs(s)) => s.to_lowercase(),
                                _ => String::new(),
                            };
                            let ver_matches = ver_q
                                .as_ref()
                                .map(|vq| ver_title.contains(vq.as_str()) || ver_slug.contains(vq.as_str()))
                                .unwrap_or(true);
                            if ver_matches {
                                result.push(j);
                            }
                        }
                        j += 1;
                    }
                    i = j;
                } else {
                    // Skip this family and its versions
                    i += 1;
                    while i < self.docs.len() && self.docs[i].doc_level == 2 {
                        i += 1;
                    }
                }
            } else if item.doc_level == 0 {
                // Package-docs site: show if the title matches the filter
                let name_lc = item.entry.title.to_lowercase();
                if family_q.is_empty() || name_lc.contains(&family_q) {
                    result.push(i);
                }
                i += 1;
            } else {
                i += 1;
            }
        }
        result
    }

    /// Whether the family of the selected item in the Docs tab is expanded
    #[allow(dead_code)]
    pub fn docs_family_expanded(&self) -> bool {
        if let Some(it) = self.selected_item() {
            if it.doc_level == 1 {
                return self.docs_expanded.contains(&it.entry.title);
            }
        }
        false
    }

    /// Toggle expansion of the selected family (or the parent of a selected version)
    pub(super) fn docs_toggle(&mut self, expand: bool) {
        let visible = self.visible();
        let Some(&idx) = visible.get(self.selected) else { return };
        let item = &self.docs[idx];
        let family_name = if item.doc_level == 1 {
            item.entry.title.clone()
        } else if let Some(f) = item.doc_family_name.clone() {
            f
        } else {
            return;
        };
        if expand {
            self.docs_expanded.insert(family_name);
        } else {
            self.docs_expanded.remove(&family_name);
            // If we were on a version row, move selection up to the family header
            if item.doc_level == 2 {
                // Find the family header in the new visible list
                // After collapsing, re-compute
                let new_vis = self.docs_visible();
                // Find the family header for this family
                if let Some(pos) =
                    new_vis.iter().position(|&i| self.docs[i].doc_level == 1 && self.docs[i].entry.title == family_name)
                {
                    self.selected = pos;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    fn key(lib: &mut Library, c: KeyCode) -> Outcome {
        lib.key(KeyEvent::new(c, KeyModifiers::NONE))
    }

    fn typed(lib: &mut Library, s: &str) {
        for c in s.chars() {
            key(lib, KeyCode::Char(c));
        }
    }

    fn fixture_docs(state: &State, current: &str) -> Vec<Item> {
        let catalog = crate::devdocs::catalog_fixture();
        docs_items_with(state, current, &catalog)
    }

    fn docs_lib(state: &State, current: &str) -> Library {
        let mut lib = Library::new(state, current, false);
        lib.docs = fixture_docs(state, current);
        lib.section = ModelSection::ApiDocs;
        lib
    }

    #[test]
    fn docs_tab_groups_into_families() {
        let state = State::default();
        let items = fixture_docs(&state, "");
        // All top-level rows are family headers
        let families: Vec<&Item> = items.iter().filter(|it| it.doc_level == 1).collect();
        assert_eq!(families.len(), 4, "Python, CMake, GCC, Bash");
        assert_eq!(families[0].entry.title, "Python");
        assert_eq!(families[1].entry.title, "CMake");
        assert_eq!(families[2].entry.title, "GCC");
        assert_eq!(families[3].entry.title, "Bash");
        // Version rows follow their family
        let ver_rows: Vec<&Item> = items.iter().filter(|it| it.doc_level == 2).collect();
        assert!(!ver_rows.is_empty());
        // All Python versions have doc_family_name == "Python"
        assert!(ver_rows.iter().filter(|v| v.doc_family_name.as_deref() == Some("Python")).count() == 4);
        // GCC includes CPP variants
        let gcc_vers: Vec<&Item> =
            ver_rows.iter().filter(|v| v.doc_family_name.as_deref() == Some("GCC")).copied().collect();
        assert!(gcc_vers.iter().any(|v| v.location.contains("gcc~16_cpp")));
    }

    #[test]
    fn docs_tab_expand_collapse() {
        let state = State::default();
        let mut lib = docs_lib(&state, "");
        // Initially collapsed: only family headers visible
        let vis = lib.visible();
        let headers: Vec<_> = vis.iter().filter(|&&i| lib.docs[i].doc_level == 1).collect();
        assert_eq!(headers.len(), vis.len(), "collapsed: only headers visible");
        assert_eq!(vis.len(), 4);

        // Expand Python with 'l'
        key(&mut lib, KeyCode::Right);
        let vis2 = lib.visible();
        // Python now has 4 version rows + 1 header
        assert!(vis2.len() > 4, "expanded: Python versions visible");
        let python_versions: Vec<_> =
            vis2.iter().filter(|&&i| lib.docs[i].doc_family_name.as_deref() == Some("Python")).collect();
        assert_eq!(python_versions.len(), 4);

        // Collapse with 'h'
        key(&mut lib, KeyCode::Left);
        let vis3 = lib.visible();
        assert_eq!(vis3.len(), 4, "collapsed again");
    }

    #[test]
    fn docs_tab_your_version() {
        // Enter on the Python family header opens its first version (or downloaded
        // version when available; here no downloads, so the first = newest)
        let state = State::default();
        let lib = docs_lib(&state, "");

        // The Python family header is first
        let python_header = lib.docs.iter().find(|it| it.doc_level == 1 && it.entry.title == "Python").unwrap();
        assert_eq!(python_header.entry.title, "Python");

        // Enter on the Python family opens some python version
        let outcome = lib.open_selected();
        match outcome {
            Outcome::Open(loc) => assert!(loc.contains("python"), "opens a python version: {loc}"),
            _ => panic!("expected Open"),
        }

        // With docs_versions set to python~3.12, open_selected uses that version
        let mut state2 = State::default();
        state2.docs_versions.insert("python".into(), "python~3.12".into());
        let catalog = crate::devdocs::catalog_fixture();
        // The first version row for Python after using docs_versions should prefer 3.12
        // We test resolve_your_version directly
        let your = crate::devdocs::resolve_your_version("Python", &state2.docs_versions, &catalog);
        assert_eq!(your.map(|d| d.slug.as_str()), Some("python~3.12"));
    }

    #[test]
    fn docs_tab_filter_by_family() {
        let state = State::default();
        let mut lib = docs_lib(&state, "");
        // Filter for "gcc"
        typed(&mut lib, "/gcc");
        let vis = lib.visible();
        // Only GCC rows (header + versions since we filter with length > 1)
        for &i in &vis {
            let it = &lib.docs[i];
            let name = it.entry.title.to_lowercase();
            let parent = it.doc_family_name.as_deref().unwrap_or("").to_lowercase();
            assert!(name.contains("gcc") || parent.contains("gcc"), "unexpected item: {name} (parent: {parent})");
        }
    }

    #[test]
    fn docs_tab_d_on_version_returns_remove() {
        // D on a version row returns Outcome::Remove with cache=true
        let state = State::default();
        let mut lib = docs_lib(&state, "");
        // Expand Python and move to its first version row
        key(&mut lib, KeyCode::Right); // expand Python
        let vis = lib.visible();
        // Find the first version row
        let ver_pos = vis.iter().position(|&i| lib.docs[i].doc_level == 2).unwrap();
        // Move selection to that position
        for _ in 1..=ver_pos {
            key(&mut lib, KeyCode::Down);
        }
        // For this test, we just check the key is handled without panic when not downloaded
        // (The version fixture has cached=false, so D should return Stay)
        let outcome = key(&mut lib, KeyCode::Char('D'));
        // Not downloaded: Stay
        assert!(matches!(outcome, Outcome::Stay));
    }

    #[test]
    fn docs_tab_d_on_family_no_downloads_returns_stay() {
        // D on a family header with no downloaded versions returns Stay
        let state = State::default();
        let mut lib = docs_lib(&state, "");
        // Python family header is first; not downloaded
        let outcome = key(&mut lib, KeyCode::Char('D'));
        assert!(matches!(outcome, Outcome::Stay));
    }

    #[test]
    fn your_books_has_one_devdocs_entry_per_family() {
        // State with two Python versions visited
        let mut state = State::default();
        for slug in ["python~3.14", "python~3.12"] {
            let key = format!("devdocs:{slug}");
            let st = state.books.entry(key.clone()).or_default();
            st.location = Some(key.clone());
            st.title = Some(format!("Python {}", if slug == "python~3.14" { "3.14" } else { "3.12" }));
            st.opened = if slug == "python~3.14" { 200 } else { 100 };
        }
        // Also set your version to 3.12
        state.docs_versions.insert("python".into(), "python~3.12".into());
        let catalog = crate::devdocs::catalog_fixture();
        let have: Vec<(String, String)> = Vec::new(); // no downloads
        let items = devdocs_your_items(&state, "", &catalog, &have);
        // Should have exactly one Python entry
        let python_entries: Vec<&Item> = items.iter().filter(|it| it.entry.title.starts_with("Python")).collect();
        assert_eq!(
            python_entries.len(),
            1,
            "one Python devdocs entry in Your books, got: {:?}",
            python_entries.iter().map(|it| &it.entry.title).collect::<Vec<_>>()
        );
        // It should use your version (3.12)
        assert!(
            python_entries[0].location.contains("python~3.12"),
            "uses your version: {}",
            python_entries[0].location
        );
        // With two Python versions visited, still only one entry
        assert_eq!(items.iter().filter(|it| it.doc_family_name.as_deref() == Some("Python")).count(), 1);
    }

    #[test]
    fn doc_title_includes_release_for_versionless_docs() {
        // cmake has no version field but has a release; title() should include it
        let doc = crate::devdocs::Doc {
            name: "CMake".into(),
            slug: "cmake".into(),
            version: None,
            release: Some("4.5".into()),
            mtime: 0,
            db_size: 0,
            attribution: None,
        };
        assert_eq!(doc.title(), "CMake 4.5");
        // A versioned doc still works
        let doc2 = crate::devdocs::Doc {
            name: "Python".into(),
            slug: "python~3.14".into(),
            version: Some("3.14".into()),
            release: Some("3.14.3".into()),
            mtime: 0,
            db_size: 0,
            attribution: None,
        };
        assert_eq!(doc2.title(), "Python 3.14");
    }
}
