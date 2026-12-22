use serde::{Deserialize, Serialize};
use std::fmt;

/// A short formatted text a person writes for a document line or an article: a small Markdown
/// subset. Paragraphs are separated by an empty line, a single line break is kept; `**bold**`,
/// `*italic*` and `***both***`; lines starting with `- ` or `* ` are bullets, lines starting
/// with `1. ` are numbered. `\*` prints a star. Everything else is printed as typed. HTML tags,
/// links and images are rejected.
///
/// The text is kept in one canonical form (LF line ends, no space around lines, at most one
/// empty line in a row), so equal texts compare equal.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct FormattedText(String);

/// Why a text was rejected.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum TextError {
    #[error("the text is empty")]
    Empty,
    #[error("the text is longer than 2000 characters")]
    TooLong,
    #[error("the text has control characters")]
    ControlCharacter,
    #[error("the text has HTML")]
    Html,
    #[error("the text has a link or an image")]
    Link,
}

/// One block of a [`FormattedText`], in reading order.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Block {
    /// The lines of a paragraph.
    Paragraph(Vec<Vec<Span>>),
    Bullets(Vec<Vec<Span>>),
    /// Numbered from `start` on.
    Numbers {
        start: u16,
        items: Vec<Vec<Span>>,
    },
}

/// A run of characters in one style.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Span {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
}

impl FormattedText {
    /// The longest text, in characters of the canonical form.
    pub const MAX_CHARS: usize = 2000;

    /// The canonical text with its marks.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The text as blocks, for printing or showing it.
    pub fn blocks(&self) -> Vec<Block> {
        let mut blocks: Vec<Block> = Vec::new();
        let mut open = false;
        for line in self.0.lines() {
            if line.is_empty() {
                open = false;
                continue;
            }
            let previous = if open { blocks.last_mut() } else { None };
            if let Some(item) = bullet(line) {
                match previous {
                    Some(Block::Bullets(items)) => items.push(spans(item)),
                    _ => blocks.push(Block::Bullets(vec![spans(item)])),
                }
            } else if let Some((number, item)) = numbered(line) {
                match previous {
                    Some(Block::Numbers { items, .. }) => items.push(spans(item)),
                    _ => blocks.push(Block::Numbers {
                        start: number,
                        items: vec![spans(item)],
                    }),
                }
            } else {
                match previous {
                    Some(Block::Paragraph(lines)) => lines.push(spans(line)),
                    _ => blocks.push(Block::Paragraph(vec![spans(line)])),
                }
            }
            open = true;
        }
        blocks
    }

    /// The text without its marks, lines separated by a line break.
    pub fn plain(&self) -> String {
        let join = |line: &Vec<Span>| line.iter().map(|span| span.text.as_str()).collect();
        self.blocks()
            .iter()
            .flat_map(|block| match block {
                Block::Paragraph(lines) | Block::Bullets(lines) => lines.iter(),
                Block::Numbers { items, .. } => items.iter(),
            })
            .map(join)
            .collect::<Vec<String>>()
            .join("\n")
    }
}

fn bullet(line: &str) -> Option<&str> {
    line.strip_prefix("- ").or_else(|| line.strip_prefix("* "))
}

/// `12. Text`: one to three digits.
fn numbered(line: &str) -> Option<(u16, &str)> {
    let (digits, text) = line.split_once(". ")?;
    ((1..=3).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit()))
        .then(|| Some((digits.parse().ok()?, text)))?
}

/// The inline marks of one line. A mark opens before a word and closes after one, so
/// `100*200*300 mm` and `3 * 4` keep their stars.
fn spans(line: &str) -> Vec<Span> {
    let chars: Vec<char> = line.chars().collect();
    let mut found = Vec::new();
    style(&chars, false, false, &mut found);
    found
}

fn push(found: &mut Vec<Span>, c: char, bold: bool, italic: bool) {
    match found.last_mut() {
        Some(last) if last.bold == bold && last.italic == italic => last.text.push(c),
        _ => found.push(Span {
            text: c.into(),
            bold,
            italic,
        }),
    }
}

/// The number of stars from `at` on.
fn stars(chars: &[char], at: usize) -> usize {
    chars.iter().skip(at).take_while(|&&c| c == '*').count()
}

/// The end of the text a mark of `count` stars at `at` opens, if it opens one.
fn closing(chars: &[char], at: usize, count: usize) -> Option<usize> {
    let word = |c: Option<&char>| c.is_some_and(|c| c.is_alphanumeric());
    let blank = |c: Option<&char>| c.is_none_or(|c| c.is_whitespace());
    let from = at + count;
    if at > 0 && word(chars.get(at - 1)) || blank(chars.get(from)) {
        return None;
    }
    let mut end = from;
    while end < chars.len() {
        match chars.get(end) {
            Some('\\') => end += 2,
            Some('*') => {
                let run = stars(chars, end);
                if run == count
                    && end > from
                    && !blank(chars.get(end - 1))
                    && !word(chars.get(end + run))
                {
                    return Some(end);
                }
                end += run;
            }
            _ => end += 1,
        }
    }
    None
}

fn style(chars: &[char], bold: bool, italic: bool, found: &mut Vec<Span>) {
    let mut at = 0;
    while let Some(&c) = chars.get(at) {
        if c == '\\' && chars.get(at + 1) == Some(&'*') {
            push(found, '*', bold, italic);
            at += 2;
            continue;
        }
        if c != '*' {
            push(found, c, bold, italic);
            at += 1;
            continue;
        }
        let count = stars(chars, at);
        let marks =
            (1..=3).contains(&count) && !(bold && count >= 2) && !(italic && count % 2 == 1);
        match closing(chars, at, count).filter(|_| marks) {
            Some(end) => {
                let inner = chars.get(at + count..end).unwrap_or_default();
                style(inner, bold || count >= 2, italic || count % 2 == 1, found);
                at = end + count;
            }
            None => {
                for _ in 0..count {
                    push(found, '*', bold, italic);
                }
                at += count;
            }
        }
    }
}

/// `<b>`, `</b>`, `<!--`: a tag, unlike `< 5 mm`.
fn has_tag(text: &str) -> bool {
    text.match_indices('<').any(|(at, _)| {
        let mut rest = text[at + 1..].chars();
        match rest.next() {
            Some('!') => true,
            Some('/') => rest.next().is_some_and(|c| c.is_ascii_alphabetic()),
            Some(c) => c.is_ascii_alphabetic() && text[at..].contains('>'),
            None => false,
        }
    })
}

fn canonical(text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    let mut lines: Vec<&str> = Vec::new();
    for line in text.split('\n').map(str::trim) {
        if !line.is_empty() || lines.last().is_some_and(|last| !last.is_empty()) {
            lines.push(line);
        }
    }
    if lines.last().is_some_and(|last| last.is_empty()) {
        lines.pop();
    }
    lines.join("\n")
}

impl TryFrom<String> for FormattedText {
    type Error = TextError;

    fn try_from(text: String) -> Result<Self, TextError> {
        text.parse()
    }
}

impl std::str::FromStr for FormattedText {
    type Err = TextError;

    fn from_str(text: &str) -> Result<Self, TextError> {
        let text = canonical(text);
        if text.is_empty() {
            return Err(TextError::Empty);
        }
        if text.chars().count() > Self::MAX_CHARS {
            return Err(TextError::TooLong);
        }
        if text.chars().any(|c| c.is_control() && c != '\n') {
            return Err(TextError::ControlCharacter);
        }
        if has_tag(&text) {
            return Err(TextError::Html);
        }
        // `[label](target)` and `![label](target)`.
        if text.contains("](") {
            return Err(TextError::Link);
        }
        Ok(Self(text))
    }
}

impl From<FormattedText> for String {
    fn from(text: FormattedText) -> Self {
        text.0
    }
}

impl fmt::Display for FormattedText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shared cases: clients that show a text themselves run them too.
    #[test]
    fn matches_the_published_cases() {
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "../../../contracts/examples/formatted-text-cases.json"
        ))
        .unwrap();
        for case in cases["valid"].as_array().unwrap() {
            let input = case["input"].as_str().unwrap();
            let text: FormattedText = input.parse().unwrap();
            assert_eq!(text.as_str(), case["text"], "{input}");
            assert_eq!(
                serde_json::to_value(text.blocks()).unwrap(),
                case["blocks"],
                "{input}"
            );
            assert_eq!(text.as_str().parse::<FormattedText>().unwrap(), text);
        }
        for input in cases["invalid"].as_array().unwrap() {
            let input = input.as_str().unwrap();
            assert!(input.parse::<FormattedText>().is_err(), "{input}");
        }
    }

    #[test]
    fn the_limit_counts_characters() {
        let longest = "ü".repeat(FormattedText::MAX_CHARS);
        assert!(longest.parse::<FormattedText>().is_ok());
        assert!(format!("{longest}x").parse::<FormattedText>().is_err());
        assert!(serde_json::from_str::<FormattedText>("\" \\n \"").is_err());
        assert!(serde_json::from_str::<FormattedText>("7").is_err());
    }

    #[test]
    fn plain_text_leaves_the_marks_out() {
        let text: FormattedText = "**Enthält** den PC.\n\n- *Regal*\n- Software\n1. Test"
            .parse()
            .unwrap();
        assert_eq!(text.plain(), "Enthält den PC.\nRegal\nSoftware\nTest");
    }
}
