//! Puts any text in Markdown without changing it. There is a function for each place, because each one has other rules.
//!
//! ```
//! use mdescape::{code, code_block, code_in_cell, text, url};
//!
//! let title = "1986. A *great* year";
//! assert_eq!(format!("- {}", text(title)), r"- 1986\. A \*great\* year");
//! assert_eq!(format!("Use {}.", code("a`b")), "Use ``a`b``.");
//! assert_eq!(format!("| {} |", code_in_cell("a|b")), r"| `a\|b` |");
//! assert_eq!(format!("[{}]({})", text("[1]"), url("/my file")), r"[\[1\]](/my%20file)");
//! assert_eq!(code_block("rust", "let a = 1;").to_string(), "```rust\nlet a = 1;\n```");
//! ```
//!
//! The program writes the marks, such as `- `, `|` or `**`, and these functions write what goes between them. What they write is
//! for [CommonMark](https://spec.commonmark.org/0.31.2/) and for [the one of GitHub](https://github.github.com/gfm/).
//!
//! They return an [`Escaped`], which is for `format!`, `write!` or `to_string`.

#![no_std]

use core::fmt::{self, Display, Formatter, Write};

/// A text for a paragraph, a title, a list, a cell of a table, the text of a link or the one of an image.
///
/// It is read as the same text, without any format, link or line of its own. A line break is a space, which is how Markdown shows
/// it. There is a `\` only where something can change without it. It does not know what goes after the text or if it is in a
/// table, so `wow!` is `wow\!`, and `a|b` is always `a\|b`.
///
/// ```
/// use mdescape::text;
///
/// assert_eq!(text("snake_case, 2 * 3 and C:\\dir").to_string(), "snake_case, 2 * 3 and C:\\dir");
/// assert_eq!(text("# <b>").to_string(), r"\# \<b>");
/// assert_eq!(text("two\nlines").to_string(), "two lines");
/// ```
#[must_use]
pub const fn text(text: &str) -> Escaped<'_> {
    Escaped(Place::Text, text)
}

/// A piece of code in a line, with its backticks.
///
/// A line break is a space. For a table there is [`code_in_cell`]. If the code is empty there is nothing, because Markdown cannot
/// write it. A code with `]:` and no `[` before it is between `<code>` and `</code>`: in a link, the backticks are not enough.
///
/// ```
/// use mdescape::code;
///
/// assert_eq!(code("Vec<T>").to_string(), "`Vec<T>`");
/// assert_eq!(code("`a`").to_string(), "`` `a` ``");
/// ```
#[must_use]
pub const fn code(code: &str) -> Escaped<'_> {
    Escaped(Place::Code, code)
}

/// A piece of code in a cell of a table, with its backticks.
///
/// There, a `|` needs a `\`, which out of a table would be a part of the code. In a table it is not possible to write `\|` between
/// backticks, so a code with it is between `<code>` and `</code>`.
///
/// ```
/// use mdescape::code_in_cell;
///
/// assert_eq!(code_in_cell("a || b").to_string(), r"`a \|\| b`");
/// assert_eq!(code_in_cell(r"a\|b").to_string(), r"<code>a\\\|b</code>");
/// ```
#[must_use]
pub const fn code_in_cell(code: &str) -> Escaped<'_> {
    Escaped(Place::CodeInCell, code)
}

/// Lines of code, with the lines of backticks before and after.
///
/// It has to be at the start of a line, and a line break has to go after it. The language can be empty. All its line breaks are
/// `\n`.
///
/// ```
/// use mdescape::code_block;
///
/// assert_eq!(code_block("", "a\nb\n").to_string(), "```\na\nb\n```");
/// assert_eq!(code_block("md", "```\na\n```").to_string(), "````md\n```\na\n```\n````");
/// ```
#[must_use]
pub const fn code_block<'a>(language: &'a str, code: &'a str) -> Escaped<'a> {
    Escaped(Place::Block(language), code)
}

/// The address of a link or an image, for between the `(` and the `)`.
///
/// A space is `%20`. The rest is the same address, so it does not look at where it goes: `javascript:` is also an address.
///
/// ```
/// use mdescape::{code, url};
///
/// let link = format!("[{}]({})", code("a_b"), url("https://a.mx/b_c?x=1&y=(2)"));
/// assert_eq!(link, r"[`a_b`](https://a.mx/b_c?x=1&y=\(2\))");
/// ```
#[must_use]
pub const fn url(url: &str) -> Escaped<'_> {
    Escaped(Place::Url, url)
}

/// What the functions return. It is written with `format!`, `write!` or `to_string`.
#[derive(Clone, Copy, Debug)]
pub struct Escaped<'a>(Place<'a>, &'a str);

#[derive(Clone, Copy, Debug)]
enum Place<'a> {
    Text,
    Code,
    CodeInCell,
    /// With the language.
    Block(&'a str),
    Url,
}

impl Display for Escaped<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let Self(place, text) = *self;
        match place {
            Place::Text => write_text(f, text),
            Place::Code | Place::CodeInCell if is_definition(text) => write_tag(f, text),
            Place::CodeInCell if text.contains(r"\|") => write_tag(f, text),
            Place::Code => write_code(f, text, "|"),
            Place::CodeInCell => write_code(f, text, r"\|"),
            Place::Block(language) => write_block(f, language, text),
            Place::Url => write_url(f, text),
        }
    }
}

fn write_text(f: &mut Formatter<'_>, text: &str) -> fmt::Result {
    let mut chars = text.chars();
    let mut start = "";
    while let Some(c) = chars.next() {
        let after = chars.as_str();
        if c == '\r' && after.starts_with('\n') {
            continue;
        }
        let shown = if is_break(c) { ' ' } else { c };
        if c.is_whitespace() && (start.is_empty() || after.is_empty()) {
            // Markdown removes the spaces of the sides, or they are the start of a code block.
            write!(f, "&#{};", u32::from(shown))?;
        } else {
            if is_mark(start, c, after) {
                f.write_char('\\')?;
            }
            f.write_char(shown)?;
        }
        start = &text[..text.len() - after.len()];
    }
    Ok(())
}

/// If this character, between these two parts of the text, needs a `\`.
fn is_mark(start: &str, c: char, after: &str) -> bool {
    let is_start = start.is_empty();
    let before = start.chars().next_back();
    let next = after.chars().next();
    let is_word_end = next.is_none_or(char::is_whitespace);
    match c {
        '`' | '[' | ']' | '|' => true,
        // With a space on each side they are nothing, as in `2 * 3`. The one of a side of the text is written as `&#32;`.
        '*' | '~' => {
            let is_apart = start.ends_with(' ') && after.starts_with(' ');
            !is_apart || start == " " || after == " "
        }
        // Neither is this one between letters, as in `snake_case`.
        '_' => !(before.is_some_and(is_letter) && next.is_some_and(is_letter)),
        '\\' => is_word_end || next.is_some_and(|c| c.is_ascii_punctuation()),
        '<' => !next.is_some_and(char::is_whitespace),
        '&' => {
            let end = after_name(after);
            end.is_empty() || end.starts_with(';')
        }
        // The program can write a link after it.
        '!' => after.is_empty(),
        // At the start of a line: quotes, titles, lists, and the lines that go below a title or before some data.
        // After the `[` of the program, `^` can be a footnote.
        '>' | '^' => is_start,
        '=' => is_start && after.trim_start_matches('=').is_empty(),
        '+' => is_start && (is_word_end || next == Some('+')),
        '-' => matches!(start, "" | ":") && (is_word_end || matches!(next, Some('-' | ':'))),
        // Only the first one of a row, so a long row is not read again for each one.
        '#' => {
            before.is_none_or(char::is_whitespace) && {
                // At the end of a title they are removed.
                let end = after.trim_start_matches('#');
                end.is_empty() || (is_start && end.starts_with(char::is_whitespace))
            }
        }
        '.' | ')' => {
            let is_number = start.len() < 10 && start.bytes().all(|b| b.is_ascii_digit());
            let www = start.as_bytes().last_chunk::<3>();
            is_number && is_word_end
                || c == '.' && www.is_some_and(|www| www.eq_ignore_ascii_case(b"www"))
        }
        // The addresses that GitHub makes a link.
        ':' => after.starts_with("//"),
        '@' => {
            before.is_some_and(|c| c.is_ascii_alphanumeric() || ".+-_".contains(c))
                && next.is_some_and(|c| c.is_ascii_alphanumeric())
        }
        _ => false,
    }
}

/// What there is after `&` and a name: with a `;` it is a character, as in `&copy;`.
fn after_name(after: &str) -> &str {
    after.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '#')
}

/// From U+2000 on, some letters are also symbols, as in `Ⓐ`.
fn is_letter(c: char) -> bool {
    c < '\u{2000}' && c.is_alphanumeric()
}

/// The line breaks of Unicode. For Markdown some of them are not, and its readers do not agree in what they are.
fn is_break(c: char) -> bool {
    matches!(c, '\n'..='\r' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// If a link with this code is the definition of another one, as `` [`a]:`](/b) `` at the start of a line.
fn is_definition(code: &str) -> bool {
    let is_escaped = |(at, _)| code[..at].ends_with('\\');
    code.split_once("]:")
        .is_some_and(|(name, _)| name.match_indices('[').all(is_escaped))
}

fn write_tag(f: &mut Formatter<'_>, code: &str) -> fmt::Result {
    f.write_str("<code>")?;
    write_text(f, code)?;
    f.write_str("</code>")
}

fn write_code(f: &mut Formatter<'_>, code: &str, pipe: &str) -> fmt::Result {
    if code.is_empty() {
        return Ok(());
    }
    let is_side = |c| c == ' ' || is_break(c);
    // Markdown removes a space of each side, if there is something else.
    let is_apart = code.starts_with('`')
        || code.ends_with('`')
        || (code.starts_with(is_side) && code.ends_with(is_side) && !code.chars().all(is_side));
    let space = if is_apart { " " } else { "" };
    let ticks = longest(code) + 1;
    write_ticks(f, ticks)?;
    f.write_str(space)?;
    let mut chars = code.chars();
    while let Some(c) = chars.next() {
        match c {
            '\r' if chars.as_str().starts_with('\n') => {}
            '|' => f.write_str(pipe)?,
            _ => f.write_char(if is_break(c) { ' ' } else { c })?,
        }
    }
    f.write_str(space)?;
    write_ticks(f, ticks)
}

fn write_block(f: &mut Formatter<'_>, language: &str, code: &str) -> fmt::Result {
    let ticks = longest(code).max(2) + 1;
    write_ticks(f, ticks)?;
    for c in language.trim().chars() {
        match c {
            '`' | '\\' | '&' => write!(f, "&#{};", u32::from(c))?,
            _ => f.write_char(if is_break(c) { ' ' } else { c })?,
        }
    }
    f.write_char('\n')?;
    // The readers do not agree in a `\r` alone.
    let mut chars = code.chars();
    while let Some(c) = chars.next() {
        match c {
            '\r' if chars.as_str().starts_with('\n') => {}
            '\r' => f.write_char('\n')?,
            _ => f.write_char(c)?,
        }
    }
    if !code.is_empty() && !code.ends_with(['\n', '\r']) {
        f.write_char('\n')?;
    }
    write_ticks(f, ticks)
}

fn write_url(f: &mut Formatter<'_>, url: &str) -> fmt::Result {
    if url.is_empty() {
        return f.write_str("<>");
    }
    let mut chars = url.chars();
    while let Some(c) = chars.next() {
        match c {
            '(' | ')' | '<' | '>' | '\\' | '|' => write!(f, "\\{c}")?,
            // A `\` before it is not enough for some readers.
            '&' if after_name(chars.as_str()).starts_with(';') => f.write_str("&amp;")?,
            _ if c == '`' || c.is_whitespace() || c.is_control() => {
                for byte in c.encode_utf8(&mut [0; 4]).bytes() {
                    write!(f, "%{byte:02X}")?;
                }
            }
            _ => f.write_char(c)?,
        }
    }
    Ok(())
}

/// How many backticks are together at most.
fn longest(code: &str) -> usize {
    code.split(|c| c != '`').map(str::len).max().unwrap_or(0)
}

fn write_ticks(f: &mut Formatter<'_>, ticks: usize) -> fmt::Result {
    (0..ticks).try_for_each(|_| f.write_char('`'))
}
