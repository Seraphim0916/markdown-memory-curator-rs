use std::collections::HashSet;

// Only whole, single-line records are candidates. Keep the retained bytes verbatim.
pub fn curate(text: &str) -> (String, Vec<usize>) {
    let lines: Vec<_> = text.split_inclusive('\n').collect();
    let mut out = String::with_capacity(text.len());
    let mut removed = Vec::new();
    let mut seen = HashSet::new();
    let mut fence = None;
    let mut front = false;
    for (i, line) in lines.iter().enumerate() {
        let plain = line.trim_end();
        let trimmed = plain.trim_start();
        if i == 0 && plain == "---" {
            front = true;
        } else if front {
            front = !matches!(plain, "---" | "...");
        } else if let Some((marker, len)) = fence {
            if trimmed.len() >= len && trimmed.trim_matches(marker).is_empty() {
                fence = None;
            }
        } else if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            let marker = trimmed.chars().next().unwrap();
            fence = Some((
                marker,
                trimmed.len() - trimmed.trim_start_matches(marker).len(),
            ));
        } else if trimmed.starts_with('#') || matches!(trimmed, "---" | "===") {
            seen.clear();
        } else if !plain.is_empty() && plain == trimmed {
            let bullet = ["- ", "* ", "+ "].iter().any(|p| plain.starts_with(p));
            let after = lines.get(i + 1).map_or("", |s| s.trim_end());
            let before_blank = i == 0 || lines[i - 1].trim().is_empty();
            let standalone =
                before_blank && after.is_empty() && plain.starts_with(char::is_alphanumeric);
            if ((bullet && !after.starts_with(char::is_whitespace)) || standalone)
                && !seen.insert(plain)
            {
                removed.push(i + 1);
                continue;
            }
        }
        out.push_str(line);
    }
    (out, removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_structure_and_line_endings() {
        let text = "# One\r\n- item\r\n- item\r\n# Two\r\n- item";
        assert_eq!(
            curate(text),
            ("# One\r\n- item\r\n# Two\r\n- item".into(), vec![3])
        );
    }

    #[test]
    fn ignores_front_matter_fences_and_continuations() {
        let text = "---\n- x\n- x\n---\n~~~rs\n- x\n- x\n~~~\n- x\n  child\n- x\n  child\n";
        assert_eq!(curate(text), (text.into(), vec![]));
    }

    #[test]
    fn notes_are_idempotent() {
        let (out, removed) = curate("Save\n\nSave\n\nOther");
        assert_eq!(removed, [3]);
        assert_eq!(curate(&out), (out, vec![]));
    }
}
