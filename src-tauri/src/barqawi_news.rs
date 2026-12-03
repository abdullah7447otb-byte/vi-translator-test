//! A newer Barqawi: looked for among the releases of Barqawi's own repository (tags `barqawi-X.Y.Z`), and
//! only said — a line at the top of the window with a button that opens the release's page. Nothing is
//! downloaded or installed here, the developer's update channel (updater.rs) and its signatures are not
//! touched, and the developer's repository is never read: a published Barqawi is built as a test build,
//! which looks for no update at all, so until this a player never learned a newer Barqawi was out.

use serde::Serialize;

/// Barqawi's releases (this fork's repository, not the developer's).
const RELEASES: &str = "https://api.github.com/repos/abdullah7447otb-byte/vi-translator-test/releases?per_page=30";
const TAG: &str = "barqawi-";

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct News {
    pub version: String,
    /// the release's page, where its .dmg is
    pub page: String,
}

/// The newest published `barqawi-X.Y.Z` release newer than `current`, from GitHub's list of releases. Drafts,
/// pre-releases (the test builds) and every other tag are passed over; a page outside the repository's own
/// releases is never returned.
pub fn newest(list: &serde_json::Value, current: &str) -> Option<News> {
    let now = crate::updater::parse_version(current)?;
    list.as_array()?
        .iter()
        .filter(|r| r["draft"].as_bool() != Some(true) && r["prerelease"].as_bool() != Some(true))
        .filter_map(|r| {
            let v = r["tag_name"].as_str()?.strip_prefix(TAG)?;
            let parsed = crate::updater::parse_version(v)?;
            let page = r["html_url"].as_str()?;
            (parsed > now && page.starts_with("https://github.com/abdullah7447otb-byte/vi-translator-test/releases/")).then(|| (parsed, News { version: v.to_string(), page: page.to_string() }))
        })
        .max_by_key(|(v, _)| *v)
        .map(|(_, n)| n)
}

/// Asked of GitHub once (a few seconds at the most; no answer is no news).
pub fn check(current: &str) -> Option<News> {
    let http = vi_translator_core::net::http_client().user_agent("barqawi").timeout(std::time::Duration::from_secs(8)).build().ok()?;
    let list: serde_json::Value = http.get(RELEASES).header("Accept", "application/vnd.github+json").send().ok()?.error_for_status().ok()?.json().ok()?;
    newest(&list, current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_barqawi_release_and_no_other() {
        let page = |t: &str| format!("https://github.com/abdullah7447otb-byte/vi-translator-test/releases/tag/{t}");
        let list = serde_json::json!([
            { "tag_name": "test-20261203-1", "prerelease": true, "html_url": page("test-20261203-1") },
            { "tag_name": "barqawi-1.8.0", "html_url": page("barqawi-1.8.0") },
            { "tag_name": "barqawi-2.0.0", "html_url": page("barqawi-2.0.0") },
            { "tag_name": "barqawi-9.0.0", "draft": true, "html_url": page("barqawi-9.0.0") },
            { "tag_name": "barqawi-8.0.0", "prerelease": true, "html_url": page("barqawi-8.0.0") },
            { "tag_name": "v7.0.0", "html_url": page("v7.0.0") },
            { "tag_name": "barqawi-6.0.0", "html_url": "https://example.com/elsewhere" },
            { "tag_name": "barqawi-1.7.2", "html_url": page("barqawi-1.7.2") },
        ]);
        assert_eq!(newest(&list, "1.7.2"), Some(News { version: "2.0.0".into(), page: page("barqawi-2.0.0") }));
        assert_eq!(newest(&list, "1.8.0").map(|n| n.version), Some("2.0.0".into()));
        // the newest already: nothing; an answer that isn't a list: nothing
        assert_eq!(newest(&list, "2.0.0"), None);
        assert_eq!(newest(&serde_json::json!({ "message": "rate limited" }), "1.0.0"), None);
    }
}
