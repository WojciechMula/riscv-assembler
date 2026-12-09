//! A converter of the small subset of AsciiDoc which is used in the
//! descriptions of instructions in riscv-unified-db.
//!
//! Supported: paragraphs, `code`, _italics_, *bold*, bullet lists, admonitions
//! (`[NOTE]` with a paragraph or a `----` block, `NOTE:`), block titles, hard
//! line breaks and a few HTML entities. Tables are kept verbatim, everything
//! else (`latexmath:[]`, `<<references>>`, attribute lists) is left as is or
//! ignored. The `<% … %>` tags of ERB are dropped, the text between them stays.
//!
//! The input is assumed to be well formed: an unclosed block lasts until the
//! end of the text.

use crate::ir::{Block, Inline};

pub fn parse(text: &str) -> Vec<Block> {
    let lines: Vec<String> = text
        .lines()
        .filter_map(|line| {
            let stripped = strip_erb(line);
            // a line with nothing but tags is dropped, a blank one is kept
            (!(stripped.trim().is_empty() && stripped != line)).then_some(stripped)
        })
        .collect();

    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    blocks(&lines)
}

fn strip_erb(line: &str) -> String {
    let mut result = String::new();
    let mut rest = line;
    while let Some(start) = rest.find("<%") {
        result.push_str(&rest[..start]);
        match rest[start..].find("%>") {
            Some(end) => rest = &rest[start + end + 2..],
            None => return result,
        }
    }
    result.push_str(rest);

    result
}

#[derive(Default)]
struct Builder {
    blocks: Vec<Block>,
    paragraph: Vec<String>,
    items: Vec<String>,
    /// The line of the last item may continue
    in_item: bool,
    title: Option<String>,
    admonition: Option<String>,
}

impl Builder {
    fn push(&mut self, block: Block) {
        let title = self.title.take();
        match (self.admonition.take(), block) {
            (Some(kind), block @ (Block::Paragraph(_) | Block::List(_))) => {
                self.blocks.push(Block::Note {
                    label: title.unwrap_or(kind),
                    body: vec![block],
                })
            }
            (_, block) => {
                if let Some(title) = title {
                    self.blocks
                        .push(Block::Paragraph(vec![Inline::Bold(title)]));
                }
                self.blocks.push(block);
            }
        }
    }

    fn flush(&mut self) {
        if !self.paragraph.is_empty() {
            let text = join(&std::mem::take(&mut self.paragraph));
            self.push(Block::Paragraph(inlines(&text)));
        }
        if !self.items.is_empty() {
            let items = std::mem::take(&mut self.items);
            self.push(Block::List(
                items.iter().map(|item| inlines(item)).collect(),
            ));
        }
        self.in_item = false;
    }
}

/// Lines are joined with a space, a hard line break (` +`) gives a newline.
fn join(lines: &[String]) -> String {
    let mut result = String::new();
    for line in lines {
        match line.strip_suffix(" +") {
            Some(line) => {
                result.push_str(line.trim_end());
                result.push('\n');
            }
            None => {
                result.push_str(line);
                result.push(' ');
            }
        }
    }

    result.trim_end().to_owned()
}

fn blocks(lines: &[&str]) -> Vec<Block> {
    let mut b = Builder::default();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i].trim();
        i += 1;

        if line.is_empty() {
            b.flush();
        } else if let Some(delimiter) = delimiter(line) {
            b.flush();
            let end = lines[i..]
                .iter()
                .position(|l| l.trim() == line)
                .map_or(lines.len(), |p| i + p);
            let inner = &lines[i..end];
            i = (end + 1).min(lines.len());

            if matches!(delimiter, '|' | '!') {
                b.push(Block::Preformatted(inner.join("\n")));
            } else if b.admonition.is_some() {
                let kind = b.admonition.take().unwrap_or_default();
                let label = b.title.take().unwrap_or(kind);
                b.blocks.push(Block::Note {
                    label,
                    body: blocks(inner),
                });
            } else {
                // an example or a listing block: the contents are the same
                let title = b.title.take();
                if let Some(title) = title {
                    b.blocks.push(Block::Paragraph(vec![Inline::Bold(title)]));
                }
                b.blocks.extend(blocks(inner));
            }
        } else if let Some(kind) = admonition_attribute(line) {
            b.flush();
            b.admonition = Some(kind);
        } else if line.starts_with('[') && line.ends_with(']') {
            // other attributes, such as the options of a table
            b.flush();
        } else if let Some(title) = block_title(line) {
            b.flush();
            b.title = Some(title.to_owned());
        } else if let Some((kind, rest)) = admonition_paragraph(line) {
            b.flush();
            b.admonition = Some(kind);
            b.paragraph.push(rest.to_owned());
        } else if let Some(item) = line.strip_prefix("* ") {
            if !b.paragraph.is_empty() {
                b.flush();
            }
            b.items.push(item.trim().to_owned());
            b.in_item = true;
        } else if b.in_item {
            if let Some(last) = b.items.last_mut() {
                last.push(' ');
                last.push_str(line);
            }
        } else {
            b.paragraph.push(line.to_owned());
        }
    }
    b.flush();

    b.blocks
}

/// The character of a line such as `----` or `|===`.
fn delimiter(line: &str) -> Option<char> {
    if let Some(first) = line.chars().next() {
        if matches!(first, '-' | '=') && line.len() >= 4 && line.chars().all(|c| c == first) {
            return Some(first);
        }
    }

    matches!(line, "|===" | "!===")
        .then(|| line.chars().next())
        .flatten()
}

const KINDS: [&str; 5] = ["NOTE", "TIP", "IMPORTANT", "WARNING", "CAUTION"];

fn capitalized(kind: &str) -> String {
    let lower = kind.to_lowercase();
    let mut chars = lower.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// `[NOTE]`
fn admonition_attribute(line: &str) -> Option<String> {
    let inner = line.strip_prefix('[')?.strip_suffix(']')?;
    KINDS
        .iter()
        .any(|k| k.eq_ignore_ascii_case(inner))
        .then(|| capitalized(inner))
}

/// `NOTE: text`
fn admonition_paragraph(line: &str) -> Option<(String, &str)> {
    let (kind, rest) = line.split_once(": ")?;
    KINDS
        .contains(&kind)
        .then(|| (capitalized(kind), rest.trim()))
}

/// `.Title`
fn block_title(line: &str) -> Option<&str> {
    let rest = line.strip_prefix('.')?;
    rest.chars()
        .next()
        .is_some_and(char::is_alphabetic)
        .then_some(rest)
}

fn entity(name: &str) -> Option<char> {
    match name {
        "ne" => Some('≠'),
        "le" => Some('≤'),
        "ge" => Some('≥'),
        "pm" => Some('±'),
        "infin" => Some('∞'),
        "gt" => Some('>'),
        "lt" => Some('<'),
        "amp" => Some('&'),
        _ => name
            .strip_prefix('#')
            .and_then(|n| n.parse().ok())
            .and_then(char::from_u32),
    }
}

fn inlines(text: &str) -> Vec<Inline> {
    let chars: Vec<char> = text.chars().collect();
    let mut result = Vec::new();
    let mut plain = String::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        let markup = match c {
            '`' => code(&chars, i).map(|(s, end)| (Inline::Code(s), end)),
            '_' | '*' => constrained(&chars, i).map(|(s, end)| {
                (
                    if c == '_' {
                        Inline::Italic(s)
                    } else {
                        Inline::Bold(s)
                    },
                    end,
                )
            }),
            _ => None,
        };

        if let Some((inline, end)) = markup {
            if !plain.is_empty() {
                result.push(Inline::Text(std::mem::take(&mut plain)));
            }
            result.push(inline);
            i = end;
        } else if let Some((decoded, end)) = (c == '&').then(|| decode(&chars, i)).flatten() {
            plain.push(decoded);
            i = end;
        } else {
            plain.push(c);
            i += 1;
        }
    }
    if !plain.is_empty() {
        result.push(Inline::Text(plain));
    }

    result
}

/// `&ne;` at `start`, with the index after it.
fn decode(chars: &[char], start: usize) -> Option<(char, usize)> {
    let end = chars[start..].iter().take(10).position(|&c| c == ';')? + start;
    let name: String = chars[start + 1..end].iter().collect();

    Some((entity(&name)?, end + 1))
}

/// `` `x` ``, the contents do not start or end with a space.
fn code(chars: &[char], start: usize) -> Option<(String, usize)> {
    if chars.get(start + 1)?.is_whitespace() {
        return None;
    }
    let end = (start + 2..chars.len()).find(|&j| chars[j] == '`')?;
    if chars[end - 1].is_whitespace() {
        return None;
    }

    Some((chars[start + 1..end].iter().collect(), end + 1))
}

/// `_x_` or `*x*`: the opening mark is not preceded by a word character and
/// the closing one is not followed by it.
fn constrained(chars: &[char], start: usize) -> Option<(String, usize)> {
    let mark = chars[start];
    if start > 0 && chars[start - 1].is_alphanumeric() {
        return None;
    }
    if chars
        .get(start + 1)
        .is_none_or(|c| c.is_whitespace() || *c == mark)
    {
        return None;
    }

    let end = (start + 2..chars.len()).find(|&j| {
        chars[j] == mark
            && !chars[j - 1].is_whitespace()
            && chars.get(j + 1).is_none_or(|c| !c.is_alphanumeric())
    })?;

    Some((chars[start + 1..end].iter().collect(), end + 1))
}

#[cfg(test)]
mod test {
    use super::*;

    fn text(s: &str) -> Inline {
        Inline::Text(s.to_owned())
    }

    fn code(s: &str) -> Inline {
        Inline::Code(s.to_owned())
    }

    #[test]
    fn test_inline() {
        assert_eq!(
            inlines("Adds `xs1` to _half_ of *it*, xd_bit."),
            [
                text("Adds "),
                code("xs1"),
                text(" to "),
                Inline::Italic("half".to_owned()),
                text(" of "),
                Inline::Bold("it".to_owned()),
                text(", xd_bit.")
            ]
        );
    }

    #[test]
    fn test_unmatched_marks_are_text() {
        assert_eq!(inlines("a ` b ` c * d"), [text("a ` b ` c * d")]);
        assert_eq!(
            inlines("`fs1`` is in `x`"),
            [code("fs1"), text("` is in "), code("x")]
        );
    }

    #[test]
    fn test_underscore_in_code_is_kept() {
        assert_eq!(inlines("`a_b_c`"), [code("a_b_c")]);
    }

    #[test]
    fn test_entities() {
        assert_eq!(
            inlines("xd &ne; x0 &#8800; &foo; &"),
            [text("xd ≠ x0 ≠ &foo; &")]
        );
    }

    #[test]
    fn test_paragraphs_and_lists() {
        let got = parse("Atomically:\n\n  * Load `x`,\n    then add.\n  * Store.\n\nDone.");

        assert_eq!(
            got,
            [
                Block::Paragraph(vec![text("Atomically:")]),
                Block::List(vec![
                    vec![text("Load "), code("x"), text(", then add.")],
                    vec![text("Store.")]
                ]),
                Block::Paragraph(vec![text("Done.")]),
            ]
        );
    }

    #[test]
    fn test_lines_are_joined_and_breaks_kept() {
        assert_eq!(parse("a\nb +\nc"), [Block::Paragraph(vec![text("a b\nc")])]);
    }

    #[test]
    fn test_note_block_with_title() {
        let got = parse("Text.\n\n.Software Hint\n[NOTE]\n----\nOne.\n\nTwo.\n----\n");

        assert_eq!(
            got,
            [
                Block::Paragraph(vec![text("Text.")]),
                Block::Note {
                    label: "Software Hint".to_owned(),
                    body: vec![
                        Block::Paragraph(vec![text("One.")]),
                        Block::Paragraph(vec![text("Two.")])
                    ],
                },
            ]
        );
    }

    #[test]
    fn test_note_paragraph() {
        let note = |s: &str| Block::Note {
            label: "Note".to_owned(),
            body: vec![Block::Paragraph(vec![text(s)])],
        };

        assert_eq!(
            parse("[NOTE]\nOne\ntwo.\n\nThree."),
            [note("One two."), Block::Paragraph(vec![text("Three.")])]
        );
        assert_eq!(parse("NOTE: One."), [note("One.")]);
    }

    #[test]
    fn test_table_is_verbatim() {
        let got = parse("[%autowidth]\n.Modes\n|===\n|a |b\n|===\nAfter.");

        assert_eq!(
            got,
            [
                Block::Paragraph(vec![Inline::Bold("Modes".to_owned())]),
                Block::Preformatted("|a |b".to_owned()),
                Block::Paragraph(vec![text("After.")]),
            ]
        );
    }

    #[test]
    fn test_erb_is_dropped() {
        let got = parse("A\n<%- if ext?(:H) -%>\nB<% x %>, C\n<%- end -%>");

        assert_eq!(got, [Block::Paragraph(vec![text("A B, C")])]);
    }

    #[test]
    fn test_unclosed_block_lasts_to_the_end() {
        let got = parse("[NOTE]\n----\nText.");

        assert_eq!(
            got,
            [Block::Note {
                label: "Note".to_owned(),
                body: vec![Block::Paragraph(vec![text("Text.")])]
            }]
        );
    }
}
