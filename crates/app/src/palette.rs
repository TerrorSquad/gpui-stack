//! The command palette's ranking, pure: which actions match what was typed, best first. The overlay itself is in
//! `app.rs`; it lists only `actions::available` (what something handles here, now).

use crate::actions::ActionDef;

/// Registry ids the palette never lists: the palette itself and the way out of it.
pub const NOT_LISTED: &[&str] = &["app.palette", "app.back"];

/// The score of `def` for `query`: none when a word doesn't match. A label starting with the query beats a word
/// start in the label, which beats a match in the description.
#[must_use]
pub fn score(def: &ActionDef, query: &str) -> Option<u32> {
    let label = def.label.to_lowercase();
    let text = format!("{label} {}", def.description.to_lowercase());
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Some(0);
    }
    let mut total = 0;
    for word in query.split_whitespace() {
        total += if label.starts_with(word) {
            3
        } else if label.split_whitespace().any(|w| w.starts_with(word)) {
            2
        } else if text.contains(word) {
            1
        } else {
            return None;
        };
    }
    Some(total)
}

/// `defs` that match `query`, best first, the registry's order among equals.
#[must_use]
pub fn rank<'a>(defs: &[&'a ActionDef], query: &str) -> Vec<&'a ActionDef> {
    let mut hits: Vec<(u32, usize, &ActionDef)> = defs
        .iter()
        .enumerate()
        .filter(|(_, d)| !NOT_LISTED.contains(&d.id))
        .filter_map(|(i, d)| score(d, query).map(|s| (s, i, *d)))
        .collect();
    hits.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    hits.into_iter().map(|(_, _, d)| d).collect()
}
