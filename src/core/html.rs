/// Convert LeetCode problem HTML into plain text suitable for a README.md.
///
/// This is intentionally a minimal, dependency-free HTML stripper — not a
/// general HTML parser. It drops tags, emits a newline for common block-level
/// tags, and decodes a short list of common entities. Good enough for
/// LeetCode problem statements, and pure (input → output, no IO).
pub fn html_to_markdown(html: &str) -> String {
    let chars: Vec<char> = html.chars().collect();
    let mut out = String::with_capacity(html.len());
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c == '<' {
            // Find the end of this tag and whether it's a closing tag.
            let is_closing = chars.get(i + 1) == Some(&'/');
            let name_start = if is_closing { i + 2 } else { i + 1 };
            let mut j = name_start;
            while j < chars.len() && chars[j].is_ascii_alphanumeric() {
                j += 1;
            }
            let tag_name: String = chars[name_start..j]
                .iter()
                .collect::<String>()
                .to_ascii_lowercase();

            // Skip to closing '>'.
            while j < chars.len() && chars[j] != '>' {
                j += 1;
            }
            if j < chars.len() {
                j += 1;
            }

            if is_block_level(&tag_name) && !out.ends_with('\n') {
                out.push('\n');
            }
            i = j;
            continue;
        }

        out.push(c);
        i += 1;
    }

    let decoded = decode_entities(&out);
    let collapsed = collapse_blank_lines(&decoded);
    collapsed.trim().to_string()
}

fn is_block_level(tag: &str) -> bool {
    matches!(
        tag,
        "p" | "br"
            | "div"
            | "li"
            | "ul"
            | "ol"
            | "pre"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "blockquote"
            | "tr"
    )
}

fn decode_entities(s: &str) -> String {
    s.replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn collapse_blank_lines(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut newline_run = 0usize;
    for c in s.chars() {
        if c == '\n' {
            newline_run += 1;
            if newline_run <= 2 {
                out.push(c);
            }
        } else {
            newline_run = 0;
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_simple_paragraph_tags() {
        let out = html_to_markdown("<p>Hello world</p>");
        assert!(out.contains("Hello world"));
        assert!(!out.contains("<p>"));
        assert!(!out.contains("</p>"));
    }

    #[test]
    fn handles_empty_input() {
        assert_eq!(html_to_markdown(""), "");
    }

    #[test]
    fn preserves_list_structure_as_text() {
        let out = html_to_markdown("<ul><li>one</li><li>two</li></ul>");
        assert!(out.contains("one"));
        assert!(out.contains("two"));
        assert!(out.contains("\n"));
    }

    #[test]
    fn preserves_code_block_content() {
        let out = html_to_markdown("<pre>let x = 1;</pre>");
        assert!(out.contains("let x = 1;"));
    }

    #[test]
    fn preserves_inline_code_text() {
        let out = html_to_markdown("<p>Given <code>nums</code> and <code>target</code></p>");
        assert!(out.contains("nums"));
        assert!(out.contains("target"));
    }

    #[test]
    fn handles_nested_structure() {
        let html = "<p>Given:</p><ol><li>Return indices</li><li>Do it fast</li></ol>";
        let out = html_to_markdown(html);
        assert!(out.contains("Given:"));
        assert!(out.contains("Return indices"));
        assert!(out.contains("Do it fast"));
    }

    #[test]
    fn decodes_common_entities() {
        let out = html_to_markdown("<p>a &lt; b &amp; c &gt; d &quot;ok&quot;</p>");
        assert!(out.contains("a < b & c > d \"ok\""));
    }

    #[test]
    fn collapses_excessive_blank_lines() {
        let html = "<p>a</p><p>b</p><p>c</p>";
        let out = html_to_markdown(html);
        assert!(!out.contains("\n\n\n"));
    }

    #[test]
    fn is_deterministic() {
        let html = "<p>Same input, same output.</p>";
        let a = html_to_markdown(html);
        let b = html_to_markdown(html);
        assert_eq!(a, b);
    }

    #[test]
    fn drops_attributes_within_tag() {
        let out = html_to_markdown(r#"<p class="x" id="y">keep me</p>"#);
        assert!(out.contains("keep me"));
        assert!(!out.contains("class"));
    }

    #[test]
    fn handles_self_closing_br() {
        let out = html_to_markdown("line one<br/>line two");
        assert!(out.contains("line one"));
        assert!(out.contains("line two"));
        assert!(out.contains("\n"));
    }
}
