//! What a copy that cannot install anything by itself looks for: the newest
//! release on GitHub, betas too. Nothing from there is run, so no key is needed.
//! The page that the user is sent to is made here, not taken from the answer.

use std::fmt;

use barre_net::Http;
use serde_json::Value;

use super::{UpdateError, Version};

/// Few enough to stay below what `Http::get` reads, and the newest come first.
const LIST: &str = "https://api.github.com/repos/leifiyoo/Barre/releases?per_page=10";
const PAGES: &str = "https://github.com/leifiyoo/Barre/releases/tag";

/// The name of a release, such as `v0.2.0` or `v0.2.0-beta.3`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tag {
    version: Version,
    beta: Option<u32>,
}

impl Tag {
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.strip_prefix('v')?;
        let (version, beta) = match text.split_once("-beta.") {
            Some((version, beta)) => (version, Some(beta.parse().ok()?)),
            None => (text, None),
        };
        let version = Version::parse(version)?;
        Some(Self { version, beta })
    }

    /// What this copy was built as. One that was built by hand has no tag and
    /// counts as older than every release of its version.
    pub fn of_this_build(tag: Option<&str>, version: &str) -> Option<Self> {
        tag.and_then(Self::parse).or_else(|| {
            let version = Version::parse(version)?;
            Some(Self {
                version,
                beta: Some(0),
            })
        })
    }

    pub fn is_beta(self) -> bool {
        self.beta.is_some()
    }

    /// The page with the downloads.
    pub fn page(self) -> String {
        format!("{PAGES}/v{self}")
    }

    /// A release comes after its betas.
    fn rank(self) -> (Version, u32) {
        (self.version, self.beta.unwrap_or(u32::MAX))
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.version.fmt(f)?;
        match self.beta {
            Some(beta) => write!(f, "-beta.{beta}"),
            None => Ok(()),
        }
    }
}

/// The newest release, if it is newer than `ours`. Betas are only for those who
/// run one.
pub fn newest(http: &dyn Http, ours: Tag) -> Result<Option<Tag>, UpdateError> {
    let list = http.get(LIST).ok_or(UpdateError::NoAnswer)?;
    let list: Vec<Value> = serde_json::from_slice(&list).map_err(|_| UpdateError::Unreadable)?;
    let tags = list
        .iter()
        .filter(|release| release["draft"] != true)
        .filter(|release| ours.is_beta() || release["prerelease"] != true)
        .filter_map(|release| Tag::parse(release["tag_name"].as_str()?))
        .filter(|tag| ours.is_beta() || !tag.is_beta());
    let newest = tags.max_by_key(|tag| tag.rank());
    Ok(newest.filter(|tag| tag.rank() > ours.rank()))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Answer(Option<&'static str>);

    impl Http for Answer {
        fn get(&self, _: &str) -> Option<Vec<u8>> {
            self.0.map(|text| text.into())
        }
    }

    const RELEASES: &str = r#"[
        {"tag_name": "v0.9.0", "draft": true, "prerelease": false},
        {"tag_name": "test-builds", "draft": false, "prerelease": true},
        {"tag_name": "v0.2.0-beta.10", "draft": false, "prerelease": true},
        {"tag_name": "v0.2.0-beta.9", "draft": false, "prerelease": true},
        {"tag_name": "v0.1.0", "draft": false, "prerelease": false}
    ]"#;

    fn found(ours: &str) -> Option<String> {
        let ours = Tag::parse(ours).unwrap();
        let found = newest(&Answer(Some(RELEASES)), ours).unwrap();
        found.map(|tag| tag.to_string())
    }

    #[test]
    fn a_beta_hears_of_newer_betas_and_a_release_only_of_releases() {
        assert_eq!(found("v0.1.0-beta.4").as_deref(), Some("0.2.0-beta.10"));
        assert_eq!(found("v0.2.0-beta.9").as_deref(), Some("0.2.0-beta.10"));
        assert_eq!(found("v0.2.0-beta.10"), None);
        assert_eq!(found("v0.2.0"), None);
        assert_eq!(found("v0.0.9").as_deref(), Some("0.1.0"));
        assert_eq!(found("v0.1.0"), None);
    }

    #[test]
    fn a_copy_built_by_hand_is_older_than_every_release_of_its_version() {
        let ours = Tag::of_this_build(None, "0.1.0").unwrap();
        assert_eq!(ours.to_string(), "0.1.0-beta.0");
        let ours = Tag::of_this_build(Some("v0.1.0-beta.6"), "0.1.0").unwrap();
        assert_eq!(ours.to_string(), "0.1.0-beta.6");
    }

    #[test]
    fn the_page_is_made_from_the_numbers_alone() {
        let page = Tag::parse("v0.1.0-beta.5").unwrap().page();
        assert_eq!(
            page,
            "https://github.com/leifiyoo/Barre/releases/tag/v0.1.0-beta.5"
        );
        for tag in ["v0.1.0-beta.5/../x", "v0.1", "0.1.0", "v0.1.0-rc.1"] {
            assert_eq!(Tag::parse(tag), None, "{tag}");
        }
    }

    #[test]
    fn no_or_a_strange_answer_is_an_error() {
        let ours = Tag::parse("v0.1.0").unwrap();
        let none = newest(&Answer(None), ours);
        assert!(matches!(none, Err(UpdateError::NoAnswer)));
        let strange = newest(&Answer(Some("{}")), ours);
        assert!(matches!(strange, Err(UpdateError::Unreadable)));
    }
}
