//! Pure-Rust Markdown document utilities (TOC extraction, LLM paste cleanup, URL rewriting, formatting).

use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    pub level: u8,
    pub text: String,
    pub slug: String,
    pub byte_offset: usize,
    pub line_number: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatKind {
    Bold,
    Italic,
    Strikethrough,
    Link,
}

pub fn strip_utf8_bom(src: &str) -> &str {
    src.strip_prefix('\u{FEFF}').unwrap_or(src)
}

pub fn extract_headings(src: &str) -> Vec<Heading> {
    let clean = strip_utf8_bom(src);
    let mut headings = Vec::new();
    let mut in_fence = false;
    let mut fence_char = '`';
    let mut fence_len = 0usize;
    let mut offset = 0usize;

    for (idx, line) in clean.split_inclusive('\n').enumerate() {
        let trimmed_start = line.trim_start_matches(' ');
        let leading_spaces = line.len() - trimmed_start.len();

        if leading_spaces <= 3 {
            if let Some((ch, count)) = detect_fence(trimmed_start) {
                if !in_fence {
                    in_fence = true;
                    fence_char = ch;
                    fence_len = count;
                } else if ch == fence_char && count >= fence_len && trimmed_start[count..].trim().is_empty() {
                    in_fence = false;
                }
                offset += line.len();
                continue;
            }
        }

        if !in_fence && leading_spaces <= 3 {
            if let Some((level, raw_text)) = parse_atx_heading(trimmed_start) {
                let text = clean_heading_text(raw_text);
                if !text.is_empty() {
                    let slug = slugify(&text);
                    headings.push(Heading {
                        level,
                        text,
                        slug,
                        byte_offset: offset,
                        line_number: idx + 1,
                    });
                }
            }
        }

        offset += line.len();
    }

    headings
}

fn detect_fence(line: &str) -> Option<(char, usize)> {
    let first = line.chars().next()?;
    if first != '`' && first != '~' {
        return None;
    }
    let count = line.chars().take_while(|&c| c == first).count();
    (count >= 3).then_some((first, count))
}

fn parse_atx_heading(line: &str) -> Option<(u8, &str)> {
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = &line[hashes..];
    if !rest.starts_with(' ') && !rest.starts_with('\t') {
        return None;
    }
    let trimmed = rest.trim().trim_end_matches('#').trim_end();
    Some((hashes as u8, trimmed))
}

fn clean_heading_text(raw: &str) -> String {
    raw.replace("**", "")
        .replace("__", "")
        .replace('`', "")
        .trim()
        .to_string()
}

pub fn slugify(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prev_dash = false;
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
            prev_dash = false;
        } else if (ch.is_whitespace() || ch == '-' || ch == '_') && !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    out.trim_end_matches('-').to_string()
}

pub fn unescape_llm_paste(raw: &str) -> String {
    let mut text = strip_utf8_bom(raw).trim().to_string();

    if text.len() >= 2 && text.starts_with('"') && text.ends_with('"') {
        if let Ok(parsed) = serde_json::from_str::<String>(&text) {
            text = parsed;
        }
    }

    let real_newlines = text.matches('\n').count();
    let escaped_newlines = text.matches("\\n").count();
    if escaped_newlines >= 2 && real_newlines <= 1 {
        text = text
            .replace("\\r\\n", "\n")
            .replace("\\n", "\n")
            .replace("\\t", "\t")
            .replace("\\\"", "\"");
    }

    let lines: Vec<&str> = text.lines().collect();
    if lines.len() >= 3 {
        let first = lines[0].trim();
        let last = lines[lines.len() - 1].trim();
        let is_md_fence = first == "```markdown" || first == "```md" || first == "```";
        if is_md_fence && last == "```" {
            let inner = &lines[1..lines.len() - 1];
            if !inner.iter().any(|l| l.trim() == "```") {
                return inner.join("\n");
            }
        }
    }

    text
}

pub fn rewrite_to_raw_url(input: &str) -> String {
    let url = input.trim();

    if let Some(rest) = url.strip_prefix("https://github.com/") {
        if let Some((repo_part, file_part)) = rest.split_once("/blob/") {
            return format!("https://raw.githubusercontent.com/{repo_part}/{file_part}");
        }
    }

    if url.starts_with("https://gitlab.com/") && url.contains("/-/blob/") {
        return url.replace("/-/blob/", "/-/raw/");
    }

    if url.starts_with("https://bitbucket.org/") && url.contains("/src/") {
        return url.replace("/src/", "/raw/");
    }

    if let Some(rest) = url.strip_prefix("https://gist.github.com/") {
        if !rest.ends_with("/raw") {
            return format!(
                "https://gist.githubusercontent.com/{}/raw",
                rest.trim_end_matches('/')
            );
        }
    }

    url.to_string()
}

pub fn apply_inline_format(
    src: &str,
    range: Range<usize>,
    kind: FormatKind,
) -> (String, Range<usize>) {
    let start = clamp_char_boundary(src, range.start.min(src.len()));
    let end = clamp_char_boundary(src, range.end.clamp(start, src.len()));
    let selected = &src[start..end];

    let (prefix, suffix, placeholder) = match kind {
        FormatKind::Bold => ("**", "**", "bold text"),
        FormatKind::Italic => ("*", "*", "italic text"),
        FormatKind::Strikethrough => ("~~", "~~", "strikethrough"),
        FormatKind::Link => ("[", "](https://)", "link text"),
    };

    let inner = if selected.is_empty() {
        placeholder
    } else {
        selected
    };

    let mut out = String::with_capacity(src.len() + prefix.len() + suffix.len() + inner.len());
    out.push_str(&src[..start]);
    out.push_str(prefix);
    let new_start = out.len();
    out.push_str(inner);
    let new_end = out.len();
    out.push_str(suffix);
    out.push_str(&src[end..]);

    (out, new_start..new_end)
}

fn clamp_char_boundary(s: &str, mut idx: usize) -> usize {
    idx = idx.min(s.len());
    while idx > 0 && !s.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

pub fn find_all_matches(haystack: &str, needle: &str, case_sensitive: bool) -> Vec<Range<usize>> {
    if needle.is_empty() {
        return Vec::new();
    }
    if case_sensitive {
        haystack
            .match_indices(needle)
            .map(|(i, m)| i..i + m.len())
            .collect()
    } else {
        let lower_hay = haystack.to_lowercase();
        let lower_needle = needle.to_lowercase();
        lower_hay
            .match_indices(&lower_needle)
            .map(|(i, m)| i..i + m.len())
            .collect()
    }
}

pub fn word_count_and_read_minutes(src: &str) -> (usize, usize) {
    let words = src.split_whitespace().count();
    let minutes = (words + 219) / 220;
    (words, minutes.max(1))
}

pub fn render_print_html(title: &str, markdown: &str) -> String {
    let escaped_title = html_escape(title);
    let escaped_body = html_escape(strip_utf8_bom(markdown));
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8" />
<title>{escaped_title}</title>
<style>
  @page {{ margin: 20mm; }}
  body {{
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, sans-serif;
    color: #18181b;
    max-width: 740px;
    margin: 32px auto;
    line-height: 1.65;
    font-size: 15px;
  }}
  pre {{
    white-space: pre-wrap;
    font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
    background: #f4f4f5;
    padding: 16px;
    border-radius: 8px;
    font-size: 13px;
  }}
</style>
</head>
<body>
  <main><pre>{escaped_body}</pre></main>
  <script>window.addEventListener('load', () => window.print());</script>
</body>
</html>
"#
    )
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_headings_and_skips_code_fences() {
        let doc = "\u{FEFF}# Title\n\n```rust\n# Not a heading\n```\n## Section **Two**\n### `Code` Sub\n";
        let h = extract_headings(doc);
        assert_eq!(h.len(), 3);
        assert_eq!(h[0].level, 1);
        assert_eq!(h[0].text, "Title");
        assert_eq!(h[1].text, "Section Two");
        assert_eq!(h[1].slug, "section-two");
        assert_eq!(h[2].level, 3);
        assert_eq!(h[2].text, "Code Sub");
    }

    #[test]
    fn unescapes_llm_paste_and_strips_wrapper_fence() {
        let escaped = r#"# Plan\n\n- Step 1\n- Step 2"#;
        assert_eq!(unescape_llm_paste(escaped), "# Plan\n\n- Step 1\n- Step 2");

        let fenced = "```markdown\n# Hello\nBody\n```";
        assert_eq!(unescape_llm_paste(fenced), "# Hello\nBody");
    }

    #[test]
    fn rewrites_git_urls_to_raw() {
        assert_eq!(
            rewrite_to_raw_url("https://github.com/vaibhav-kakde-in/mdhero/blob/main/README.md"),
            "https://raw.githubusercontent.com/vaibhav-kakde-in/mdhero/main/README.md"
        );
        assert_eq!(
            rewrite_to_raw_url("https://gitlab.com/org/repo/-/blob/main/doc.md"),
            "https://gitlab.com/org/repo/-/raw/main/doc.md"
        );
    }

    #[test]
    fn applies_inline_markdown_formatting() {
        let (out, sel) = apply_inline_format("hello world", 6..11, FormatKind::Bold);
        assert_eq!(out, "hello **world**");
        assert_eq!(&out[sel], "world");
    }
}
