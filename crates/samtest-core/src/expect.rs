use std::fs;
use std::path::{Path, PathBuf};

#[macro_export]
macro_rules! expect_snapshot {
    ($value:expr, $expected:expr) => {
        $crate::expect::record_snapshot(&$value, $expected, file!(), line!(), column!())
    };
}

pub fn record_snapshot<T: ToString>(value: &T, expected: &str, file: &str, line: u32, column: u32) {
    let actual = value.to_string();
    if is_update_enabled() {
        if let Err(err) = update_snapshot_in_file(file, line, column, &actual) {
            panic!("Samtest snapshot update failed: {}", err);
        }
        return;
    }

    if actual != expected {
        panic!("Expected: {}\nReceived: {}", expected, actual);
    }
}

#[macro_export]
macro_rules! expect_output {
    ($out:ident, $block:block, $expected:expr) => {{
        let mut __samtest_out = String::new();
        let $out = &mut __samtest_out;
        $block
        $crate::expect::record_snapshot(&__samtest_out, $expected, file!(), line!(), column!())
    }};
}

fn is_update_enabled() -> bool {
    matches!(
        std::env::var("SAMTEST_UPDATE").as_deref(),
        Ok("1") | Ok("true")
    )
}

fn update_snapshot_in_file(
    file: &str,
    line: u32,
    _column: u32,
    actual: &str,
) -> Result<(), String> {
    let path = resolve_source_path(file).ok_or_else(|| "source file not found".to_string())?;
    let contents = fs::read_to_string(&path).map_err(|err| err.to_string())?;
    let offset = line_offset(&contents, line).ok_or_else(|| "line not found".to_string())?;
    let range = find_expect_literal_range(&contents, offset)
        .ok_or_else(|| "expect_snapshot! literal not found".to_string())?;
    let replacement = format_string_literal(actual);
    let updated = format!(
        "{}{}{}",
        &contents[..range.start],
        replacement,
        &contents[range.end..]
    );
    fs::write(&path, updated).map_err(|err| err.to_string())?;
    Ok(())
}

fn resolve_source_path(file: &str) -> Option<PathBuf> {
    let path = Path::new(file);
    if path.is_absolute() && path.exists() {
        return Some(path.to_path_buf());
    }

    if let Ok(cwd) = std::env::current_dir() {
        let direct = cwd.join(path);
        if direct.exists() {
            return Some(direct);
        }

        let mut current = cwd.as_path();
        loop {
            let candidate = current.join(path);
            if candidate.exists() {
                return Some(candidate);
            }
            if let Some(parent) = current.parent() {
                current = parent;
            } else {
                break;
            }
        }
    }
    None
}

fn line_offset(contents: &str, line: u32) -> Option<usize> {
    if line == 0 {
        return None;
    }
    let mut offset = 0usize;
    let mut current = 1u32;
    for (idx, ch) in contents.char_indices() {
        if current == line {
            return Some(offset);
        }
        if ch == '\n' {
            current += 1;
            offset = idx + 1;
        }
    }
    if current == line {
        Some(offset)
    } else {
        None
    }
}

#[derive(Clone, Copy)]
struct Range {
    start: usize,
    end: usize,
}

fn find_expect_literal_range(contents: &str, offset: usize) -> Option<Range> {
    let needle_snapshot = "expect_snapshot!";
    let needle_output = "expect_output!";
    let snapshot_pos = contents[offset..]
        .find(needle_snapshot)
        .map(|pos| pos + offset);
    let output_pos = contents[offset..]
        .find(needle_output)
        .map(|pos| pos + offset);
    let (start, needle_len) = match (snapshot_pos, output_pos) {
        (Some(s), Some(o)) => {
            if s <= o {
                (s, needle_snapshot.len())
            } else {
                (o, needle_output.len())
            }
        }
        (Some(s), None) => (s, needle_snapshot.len()),
        (None, Some(o)) => (o, needle_output.len()),
        (None, None) => return None,
    };
    let after = contents[start + needle_len..].find('(')? + start + needle_len + 1;
    let mut idx = after;
    let mut depth = 0i32;
    let mut seen_comma = false;
    let bytes = contents.as_bytes();
    while idx < contents.len() {
        match bytes[idx] as char {
            '(' => depth += 1,
            ')' => {
                if depth == 0 {
                    break;
                }
                depth -= 1;
            }
            ',' if depth == 0 => {
                seen_comma = true;
                idx += 1;
                break;
            }
            '"' | 'r' => {
                if let Some((_, next)) = scan_string_literal(contents, idx) {
                    idx = next;
                    continue;
                }
            }
            _ => {}
        }
        idx += 1;
    }

    if !seen_comma {
        return None;
    }

    while idx < contents.len() && contents.as_bytes()[idx].is_ascii_whitespace() {
        idx += 1;
    }
    let (range, _) = scan_string_literal(contents, idx)?;
    Some(range)
}

fn scan_string_literal(contents: &str, start: usize) -> Option<(Range, usize)> {
    let bytes = contents.as_bytes();
    if bytes.get(start)? == &b'"' {
        let mut idx = start + 1;
        while idx < contents.len() {
            if bytes[idx] == b'\\' {
                idx += 2;
                continue;
            }
            if bytes[idx] == b'"' {
                return Some((
                    Range {
                        start,
                        end: idx + 1,
                    },
                    idx + 1,
                ));
            }
            idx += 1;
        }
        return None;
    }

    if bytes.get(start)? != &b'r' {
        return None;
    }

    let mut hash_count = 0usize;
    let mut idx = start + 1;
    while idx < contents.len() && bytes[idx] == b'#' {
        hash_count += 1;
        idx += 1;
    }
    if bytes.get(idx)? != &b'"' {
        return None;
    }
    idx += 1;
    let end_seq = format!("\"{}", "#".repeat(hash_count));
    if let Some(end) = contents[idx..].find(&end_seq) {
        let end = idx + end;
        let end_idx = end + end_seq.len();
        return Some((
            Range {
                start,
                end: end_idx,
            },
            end_idx,
        ));
    }
    None
}

fn format_string_literal(value: &str) -> String {
    if value.contains('\n') || value.contains('"') {
        let mut hashes = 1usize;
        loop {
            let needle = format!("\"{}", "#".repeat(hashes));
            if !value.contains(&needle) {
                break;
            }
            hashes += 1;
        }
        let hash_marks = "#".repeat(hashes);
        format!("r{hash_marks}\"{value}\"{hash_marks}")
    } else {
        format!("\"{}\"", value)
    }
}

#[cfg(test)]
mod tests {
    use super::{find_expect_literal_range, format_string_literal, update_snapshot_in_file};
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn formats_raw_string_for_newlines() {
        let literal = format_string_literal("line1\nline2");
        assert!(literal.starts_with("r#\""));
        assert!(literal.ends_with("\"#"));
    }

    #[test]
    fn finds_literal_range() {
        let input = "fn t(){ expect_snapshot!(value, \"nope\"); }";
        let range = find_expect_literal_range(input, 0).expect("range");
        assert_eq!(&input[range.start..range.end], "\"nope\"");
    }

    #[test]
    fn finds_output_literal_range() {
        let input = "fn t(){ expect_output!({ println!(\"hi\"); }, \"\"); }";
        let range = find_expect_literal_range(input, 0).expect("range");
        assert_eq!(&input[range.start..range.end], "\"\"");
    }

    #[test]
    fn updates_file_literal() {
        let dir = tempdir().expect("tempdir");
        let file_path = dir.path().join("sample.rs");
        fs::write(&file_path, "fn t(){ expect_snapshot!(value, \"\"); }\n").expect("write");

        update_snapshot_in_file(file_path.to_str().expect("path"), 1, 1, "hello").expect("update");
        let updated = fs::read_to_string(&file_path).expect("read");
        assert!(updated.contains("\"hello\""));
    }

    #[test]
    fn updates_output_literal() {
        let dir = tempdir().expect("tempdir");
        let file_path = dir.path().join("sample.rs");
        fs::write(
            &file_path,
            "fn t(){ expect_output!({ println!(\"hi\"); }, \"\"); }\n",
        )
        .expect("write");

        update_snapshot_in_file(file_path.to_str().expect("path"), 1, 1, "hi\n").expect("update");
        let updated = fs::read_to_string(&file_path).expect("read");
        assert!(updated.contains("\"hi\n\""));
    }

    #[test]
    fn record_snapshot_updates_with_env() {
        let dir = tempdir().expect("tempdir");
        let file_path = dir.path().join("sample.rs");
        fs::write(&file_path, "fn t(){ expect_snapshot!(value, \"\"); }\n").expect("write");
        unsafe {
            std::env::set_var("SAMTEST_UPDATE", "1");
        }
        super::record_snapshot(&"hello", "", file_path.to_str().expect("path"), 1, 1);
        let updated = fs::read_to_string(&file_path).expect("read");
        assert!(updated.contains("\"hello\""));
        unsafe {
            std::env::remove_var("SAMTEST_UPDATE");
        }
    }
}
