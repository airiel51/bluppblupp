use regex::Regex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormattedSpan {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormattedBlock {
    Blank,
    Heading(Vec<FormattedSpan>),
    Bullet(Vec<FormattedSpan>),
    Numbered {
        prefix: String,
        spans: Vec<FormattedSpan>,
    },
    Paragraph(Vec<FormattedSpan>),
}

fn clean_raw_markdown_symbols(text: &str) -> String {
    let re_hashes = Regex::new(r"^#{1,6}\s*").unwrap();
    let s = re_hashes.replace_all(text, "");
    let s = s.replace("**", "").replace("__", "").replace('*', "");
    s
}

/// Strips markdown symbols into clean plain text (1:1 parity with `BluppFormattedText.stripMarkdown`).
pub fn strip_markdown(input: &str) -> String {
    let re_heading = Regex::new(r"(?m)^#{1,6}\s+").unwrap();
    let re_bullet = Regex::new(r"(?m)^\s*[\*\-]\s+").unwrap();
    let mut out = re_heading.replace_all(input, "").to_string();
    out = re_bullet.replace_all(&out, "• ").to_string();
    out = out
        .replace("***", "")
        .replace("**", "")
        .replace("___", "")
        .replace("__", "")
        .replace('*', "");
    out
}

/// Parses inline bold/italic spans (`***`, `___`, `**`, `__`, `*`, `_`) and strips leftover raw markers.
pub fn parse_inline_spans(text: &str) -> Vec<FormattedSpan> {
    let re = Regex::new(
        r"(\*\*\*[^\*]+\*\*\*|___[^_]+___|\*\*[^\*]+\*\*|__[^_]+__|\*[^\*]+\*|_[^_]+_)",
    )
    .unwrap();
    let mut spans = Vec::new();
    let mut last_end = 0;

    for m in re.find_iter(text) {
        if m.start() > last_end {
            let plain = clean_raw_markdown_symbols(&text[last_end..m.start()]);
            if !plain.is_empty() {
                spans.push(FormattedSpan {
                    text: plain,
                    bold: false,
                    italic: false,
                });
            }
        }
        let token = m.as_str();
        let (inner, bold, italic) = if (token.starts_with("***") && token.ends_with("***"))
            || (token.starts_with("___") && token.ends_with("___"))
        {
            (&token[3..token.len() - 3], true, true)
        } else if (token.starts_with("**") && token.ends_with("**"))
            || (token.starts_with("__") && token.ends_with("__"))
        {
            (&token[2..token.len() - 2], true, false)
        } else if (token.starts_with('*') && token.ends_with('*'))
            || (token.starts_with('_') && token.ends_with('_'))
        {
            (&token[1..token.len() - 1], false, true)
        } else {
            (token, false, false)
        };
        let cleaned = clean_raw_markdown_symbols(inner);
        if !cleaned.is_empty() {
            spans.push(FormattedSpan {
                text: cleaned,
                bold,
                italic,
            });
        }
        last_end = m.end();
    }

    if last_end < text.len() {
        let tail = clean_raw_markdown_symbols(&text[last_end..]);
        if !tail.is_empty() {
            spans.push(FormattedSpan {
                text: tail,
                bold: false,
                italic: false,
            });
        }
    }

    spans
}

/// Parses multiline AI response text into structured blocks (headings, bullets, numbered lists, paragraphs).
pub fn parse_formatted_blocks(text: &str) -> Vec<FormattedBlock> {
    let re_heading = Regex::new(r"^#{1,6}\s+(.*)$").unwrap();
    let re_bullet = Regex::new(r"^[\*\-•]\s+(.*)$").unwrap();
    let re_numbered = Regex::new(r"^(\d+[\.\)])\s+(.*)$").unwrap();

    let mut blocks = Vec::new();
    for raw_line in text.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            blocks.push(FormattedBlock::Blank);
            continue;
        }
        if let Some(caps) = re_heading.captures(trimmed) {
            let content = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            blocks.push(FormattedBlock::Heading(parse_inline_spans(content)));
        } else if let Some(caps) = re_bullet.captures(trimmed) {
            let content = caps.get(1).map(|m| m.as_str()).unwrap_or("");
            blocks.push(FormattedBlock::Bullet(parse_inline_spans(content)));
        } else if let Some(caps) = re_numbered.captures(trimmed) {
            let prefix = caps.get(1).map(|m| m.as_str()).unwrap_or("1.").to_string();
            let content = caps.get(2).map(|m| m.as_str()).unwrap_or("");
            blocks.push(FormattedBlock::Numbered {
                prefix,
                spans: parse_inline_spans(content),
            });
        } else {
            blocks.push(FormattedBlock::Paragraph(parse_inline_spans(trimmed)));
        }
    }
    blocks
}
