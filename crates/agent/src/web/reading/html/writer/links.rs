use crate::web::reading::html::writer::{Link, Writer};

impl Writer {
    pub(super) fn leads_to(&self, href: &str) -> Option<String> {
        let href = href.trim();
        if href.is_empty() || href.starts_with('#') {
            return None;
        }
        let mut leads = self.base.join(href).ok()?;
        if !matches!(leads.scheme(), "http" | "https") {
            return None;
        }
        leads.set_fragment(None);
        if leads == self.page {
            return None;
        }
        if leads.origin() != self.base.origin() {
            return Some(leads.into());
        }
        let path = leads.path();
        Some(match leads.query() {
            Some(query) => format!("{path}?{query}"),
            None => path.to_owned(),
        })
    }

    pub(super) fn end_link(&mut self) {
        let Some(Link { start, leads }) = self.link.take() else {
            return;
        };
        let shown = self.out.get(start..).unwrap_or_default();
        if matches!(shown.trim(), "¶" | "#" | "§" | "🔗") {
            self.out.truncate(start);
            return;
        }
        let Some(leads) = leads.filter(|_| !shown.trim().is_empty()) else {
            return;
        };
        let is_address = shown.trim_end_matches('/') == leads.trim_end_matches('/');
        if is_address {
            return;
        }
        if shown.contains('\n') {
            self.out += &format!(" ({leads})");
        } else {
            self.out.insert(start, '[');
            self.out += &format!("]({leads})");
        }
    }
}
