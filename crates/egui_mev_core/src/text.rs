//! Unicode-safe text search and truncation helpers.

/// Find all non-overlapping UTF-8 byte ranges matching `query` in `text`.
///
/// Case-insensitive matching walks character boundaries safely so length-changing
/// Unicode case folds never produce invalid byte offsets.
#[must_use]
pub fn find_matches(text: &str, query: &str, case_sensitive: bool) -> Vec<(usize, usize)> {
    if query.is_empty() {
        return Vec::new();
    }
    if case_sensitive {
        return text
            .match_indices(query)
            .map(|(index, matched)| (index, index + matched.len()))
            .collect();
    }
    let needle: Vec<char> = query.chars().flat_map(char::to_lowercase).collect();
    if needle.is_empty() {
        return Vec::new();
    }
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let mut j = i;
        let mut matched = 0;
        let mut ok = true;
        while matched < needle.len() {
            let Some(&(_, ch)) = chars.get(j) else {
                ok = false;
                break;
            };
            for lc in ch.to_lowercase() {
                if needle.get(matched) == Some(&lc) {
                    matched += 1;
                } else {
                    ok = false;
                    break;
                }
            }
            if !ok {
                break;
            }
            j += 1;
        }
        if ok && matched == needle.len() {
            let start = chars[i].0;
            let end = chars.get(j).map_or(text.len(), |&(byte, _)| byte);
            out.push((start, end));
            i = j.max(i + 1);
        } else {
            i += 1;
        }
    }
    out
}

/// Truncate `text` to at most `max_chars` Unicode scalar values, appending `"…"`
/// when trimmed.
#[must_use]
pub fn ellipsize(text: &str, max_chars: usize) -> String {
    match text.char_indices().nth(max_chars.saturating_sub(1)) {
        Some((index, _)) if text.chars().count() > max_chars => {
            format!("{}…", text[..index].trim_end())
        }
        _ => text.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_matches_handles_unicode_case_modes() {
        let sample = "Hello hello HELLO café CAFÉ ß ss";
        assert_eq!(
            find_matches(sample, "hello", false),
            vec![(0, 5), (6, 11), (12, 17)]
        );
        assert_eq!(find_matches(sample, "hello", true), vec![(6, 11)]);
        assert_eq!(find_matches(sample, "café", false).len(), 2);
        assert_eq!(find_matches(sample, "ss", false).len(), 1);
        assert!(find_matches(sample, "", false).is_empty());
    }

    #[test]
    fn ellipsize_cuts_at_char_boundaries() {
        assert_eq!(ellipsize("abcdef", 4), "abc…");
        assert_eq!(ellipsize("abc", 4), "abc");
        assert_eq!(ellipsize("café!", 4), "caf…");
    }
}
