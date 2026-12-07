use super::*;

impl App {
    // ---------------------------------------------------------------- hints

    pub(crate) fn start_hints(&mut self, purpose: HintPurpose) {
        let mut labels = Vec::new();
        match purpose {
            HintPurpose::OpenLink | HintPurpose::OpenInBrowser | HintPurpose::CopyUrl => {
                let mut seen = HashSet::new();
                let links: Vec<ScreenLink> = self.screen_links.clone();
                let names = hint_labels(links.len());
                for (sl, name) in links.iter().zip(names) {
                    if purpose == HintPurpose::CopyUrl && !seen.insert(sl.link) {
                        continue;
                    }
                    labels.push(HintLabel { label: name, x: sl.x0, y: sl.y, payload: HintPayload::Link(sl.link) });
                }
            }
            HintPurpose::Copy | HintPurpose::Send { .. } => {
                let h = self.view_h();
                let mut vis = Vec::new();
                for (i, t) in self.layout.targets.iter().enumerate() {
                    let wanted = match &t.kind {
                        TargetKind::Term { commands, .. } => !commands.is_empty(),
                        TargetKind::Code { .. } => true,
                        TargetKind::Table { .. } => purpose == HintPurpose::Copy,
                        _ => false,
                    };
                    if wanted && t.end > self.top && t.start < self.top + h {
                        vis.push(i);
                    }
                }
                let names = hint_labels(vis.len());
                for (t, name) in vis.into_iter().zip(names) {
                    let tg = &self.layout.targets[t];
                    let line = tg.start.max(self.top);
                    let y = self.geo.text.y + (line - self.top) as u16;
                    labels.push(HintLabel { label: name, x: self.geo.text.x, y, payload: HintPayload::Target(t) });
                }
            }
        }
        if labels.is_empty() {
            self.toast(match purpose {
                HintPurpose::OpenLink | HintPurpose::OpenInBrowser | HintPurpose::CopyUrl => "No links on screen",
                _ => "No code blocks on screen",
            });
            return;
        }
        if labels.len() == 1 {
            let p = labels[0].payload.clone();
            self.do_hint(purpose, p);
            return;
        }
        self.mode = Mode::Hints(Hints { purpose, labels, typed: String::new() });
    }

    pub(crate) fn do_hint(&mut self, purpose: HintPurpose, payload: HintPayload) {
        match (purpose, payload) {
            (HintPurpose::OpenLink, HintPayload::Link(l)) => {
                let link = self.page.links[l].clone();
                self.follow(&link);
            }
            (HintPurpose::OpenInBrowser, HintPayload::Link(l)) => {
                let link = self.page.links[l].clone();
                let url = match &link.target {
                    Target::External(u) => u.clone(),
                    Target::Internal { .. } | Target::File(_) | Target::Footnote(_) => {
                        self.book.source.web_url(&link.href).unwrap_or(link.href.clone())
                    }
                };
                self.open_in_browser(&url);
            }
            (HintPurpose::CopyUrl, HintPayload::Link(l)) => {
                let link = self.page.links[l].clone();
                let url = match &link.target {
                    Target::External(u) => u.clone(),
                    Target::Internal { .. } | Target::File(_) | Target::Footnote(_) => {
                        self.book.source.web_url(&link.href).unwrap_or(link.href.clone())
                    }
                };
                self.copy(&url, "URL");
            }
            (HintPurpose::Copy, HintPayload::Target(t)) => {
                let (text, what) = self.target_text(t, 'c');
                self.copy(&text, what);
            }
            (HintPurpose::Send { run }, HintPayload::Target(t)) => self.send_target(t, run),
            _ => {}
        }
    }
}
