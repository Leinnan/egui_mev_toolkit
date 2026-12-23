//! Line-by-line LCS diff with context lines and collapsed unchanged gaps.

/// Role of one entry in a line diff.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffKind {
    /// Unchanged context line present in both texts.
    Same,
    /// Present only in the old text.
    Old,
    /// Present only in the new text.
    New,
    /// Collapsed run of unchanged lines (or a line-ending-only notice).
    Gap,
}

/// One line or gap summary emitted by [`changed_lines`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLine {
    pub kind: DiffKind,
    pub text: String,
}

/// Default number of unchanged lines kept around each changed line.
pub const DEFAULT_CONTEXT: usize = 2;
/// Default cap on LCS table cells (`old_mid.len() * new_mid.len()`).
pub const DEFAULT_MAX_CELLS: usize = 1_000_000;

/// Compute changed lines between `old` and `new` using default context and
/// cell limits. Returns an empty vector when the two strings are equal.
#[must_use]
pub fn changed_lines(old: &str, new: &str) -> Vec<DiffLine> {
    changed_lines_with_options(old, new, DEFAULT_CONTEXT, DEFAULT_MAX_CELLS)
}

/// Compute changed lines with custom `context` lines around changes and a
/// custom `max_cells` limit for the LCS table.
#[must_use]
pub fn changed_lines_with_options(
    old: &str,
    new: &str,
    context: usize,
    max_cells: usize,
) -> Vec<DiffLine> {
    if old == new {
        return Vec::new();
    }
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    let prefix = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let suffix = a[prefix..]
        .iter()
        .rev()
        .zip(b[prefix..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let am = &a[prefix..a.len() - suffix];
    let bm = &b[prefix..b.len() - suffix];
    let mut all: Vec<(DiffKind, &str)> = a[..prefix].iter().map(|l| (DiffKind::Same, *l)).collect();
    all.extend(middle(am, bm, max_cells));
    all.extend(a[a.len() - suffix..].iter().map(|l| (DiffKind::Same, *l)));
    if all.iter().all(|(kind, _)| *kind == DiffKind::Same) {
        return vec![DiffLine {
            kind: DiffKind::Gap,
            text: "Only line endings differ".to_owned(),
        }];
    }
    hunks(&all, context)
}

fn middle<'a>(a: &[&'a str], b: &[&'a str], max_cells: usize) -> Vec<(DiffKind, &'a str)> {
    let (n, m) = (a.len(), b.len());
    if n == 0 || m == 0 || n.saturating_mul(m) > max_cells {
        return a
            .iter()
            .map(|l| (DiffKind::Old, *l))
            .chain(b.iter().map(|l| (DiffKind::New, *l)))
            .collect();
    }
    let width = m + 1;
    let mut lcs = vec![0_u32; (n + 1) * width];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[i * width + j] = if a[i] == b[j] {
                lcs[(i + 1) * width + j + 1] + 1
            } else {
                lcs[(i + 1) * width + j].max(lcs[i * width + j + 1])
            };
        }
    }
    let mut i = 0;
    let mut j = 0;
    let mut out = Vec::with_capacity(n + m);
    while i < n && j < m {
        if a[i] == b[j] {
            out.push((DiffKind::Same, a[i]));
            i += 1;
            j += 1;
        } else if lcs[(i + 1) * width + j] >= lcs[i * width + j + 1] {
            out.push((DiffKind::Old, a[i]));
            i += 1;
        } else {
            out.push((DiffKind::New, b[j]));
            j += 1;
        }
    }
    out.extend(a[i..].iter().map(|l| (DiffKind::Old, *l)));
    out.extend(b[j..].iter().map(|l| (DiffKind::New, *l)));
    out
}

fn hunks(all: &[(DiffKind, &str)], context: usize) -> Vec<DiffLine> {
    let near = |i: usize| {
        let lo = i.saturating_sub(context);
        let hi = (i + context + 1).min(all.len());
        all[lo..hi].iter().any(|(kind, _)| *kind != DiffKind::Same)
    };
    let mut out = Vec::new();
    let mut skipped = 0_usize;
    for (i, &(kind, text)) in all.iter().enumerate() {
        if kind == DiffKind::Same && !near(i) {
            skipped += 1;
            continue;
        }
        if skipped > 0 {
            out.push(gap(skipped));
            skipped = 0;
        }
        out.push(DiffLine {
            kind,
            text: text.to_owned(),
        });
    }
    if skipped > 0 {
        out.push(gap(skipped));
    }
    out
}

fn gap(n: usize) -> DiffLine {
    DiffLine {
        kind: DiffKind::Gap,
        text: if n == 1 {
            "1 unchanged line".to_owned()
        } else {
            format!("{n} unchanged lines")
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(lines: &[DiffLine]) -> Vec<(DiffKind, &str)> {
        lines.iter().map(|l| (l.kind, l.text.as_str())).collect()
    }

    #[test]
    fn changed_lines_show_context_and_gaps() {
        assert!(changed_lines("a\nb\n", "a\nb\n").is_empty());
        let old = "1\n2\n3\n4\n5\nold\n7\n8\n9\n10\n";
        let new = "1\n2\n3\n4\n5\nnew\n7\n8\n9\n10\nadded\n";
        use DiffKind::*;
        assert_eq!(
            kinds(&changed_lines(old, new)),
            vec![
                (Gap, "3 unchanged lines"),
                (Same, "4"),
                (Same, "5"),
                (Old, "old"),
                (New, "new"),
                (Same, "7"),
                (Same, "8"),
                (Same, "9"),
                (Same, "10"),
                (New, "added"),
            ]
        );
        assert_eq!(
            kinds(&changed_lines(
                "x\n1\n2\n3\n4\n5\n6\n",
                "y\n1\n2\n3\n4\n5\n6\n"
            ))
            .last(),
            Some(&(Gap, "4 unchanged lines"))
        );
        assert_eq!(
            kinds(&changed_lines("a", "a\n")),
            vec![(Gap, "Only line endings differ")]
        );
    }

    #[test]
    fn large_replaced_middle_skips_lcs_table() {
        let big_a: String = (0..100).map(|i| format!("a{i}\n")).collect();
        let big_b: String = (0..100).map(|i| format!("b{i}\n")).collect();
        let diff = changed_lines_with_options(&big_a, &big_b, 2, 10);
        assert_eq!(diff.len(), 200);
    }
}
