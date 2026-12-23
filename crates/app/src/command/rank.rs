/// How well `text` fits what was typed. Smaller is better, `None` is no match.
fn score(query: &str, text: &str) -> Option<u8> {
    let text = text.to_lowercase();
    if text.starts_with(query) {
        Some(0)
    } else if text
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| word.starts_with(query))
    {
        Some(1)
    } else {
        text.contains(query).then_some(2)
    }
}

/// The best `most` items, by the best of their texts. Equal ones keep their
/// order. An empty query fits everything.
pub fn best<T>(
    query: &str,
    items: impl IntoIterator<Item = T>,
    most: usize,
    texts: impl Fn(&T) -> Vec<String>,
) -> Vec<T> {
    let query = query.trim().to_lowercase();
    let mut fits: Vec<_> = items
        .into_iter()
        .filter_map(|item| {
            let scores = texts(&item).into_iter();
            let best = scores.filter_map(|text| score(&query, &text)).min()?;
            Some((best, item))
        })
        .collect();
    fits.sort_by_key(|(score, _)| *score);
    fits.into_iter().take(most).map(|(_, item)| item).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find<'a>(query: &str, items: &[&'a str]) -> Vec<&'a str> {
        best(query, items.iter().copied(), 3, |item| {
            vec![(*item).to_owned()]
        })
    }

    #[test]
    fn command_search_ranks_prefix_before_substring() {
        let items = ["Unarchive", "Move to archive", "Archive", "Reply"];
        assert_eq!(
            find("arch", &items),
            ["Archive", "Move to archive", "Unarchive"]
        );
    }

    #[test]
    fn case_and_spaces_do_not_matter_and_there_is_a_limit() {
        assert_eq!(
            find(" ÜBER ", &["Mein über", "Über uns"]),
            ["Über uns", "Mein über"]
        );
        assert_eq!(find("", &["a", "b", "c", "d"]), ["a", "b", "c"]);
        assert!(find("x", &["a"]).is_empty());
    }
}
