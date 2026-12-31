//! What two readers of Markdown that are not ours understand, in each place where a text can go.

use mdescape::{Escaped, code, code_block, code_in_cell, text, url};
use proptest::prelude::*;

/// Pieces that are something in Markdown, or almost.
const PIECES: &str = "\
a b foo bar_baz é имя 2026 1. 1) 12. 1234567890. . ) ( # ## ####### > < <b> </b> <!-- <? <a@b> & &amp; &#35; &copy &lt; ; \\ \\\\ \
` `` ``` ~ ~~ ~~~ * ** *** _ __ - -- --- + +++ = == === | || \\| [ ] [x] [^1] [a]: ]( (x) ! ![ : :-- --: :: // http:// \
https://a.mx/b_c ftp:// www. WWW.a.mx a@b.mx @ana #12 $ $x$ \" ' {} ^ % / ? , { } Ⓐ “ — 文";

fn any_text() -> impl Strategy<Value = String> {
    let pieces: Vec<_> = PIECES.split(' ').collect();
    let spaces = vec![
        " ", " ", "  ", "    ", "\t", "\n", "\r\n", "\r", "\n\n", "\u{a0}", "\u{c}", "\u{85}",
    ];
    let piece = prop_oneof![
        6 => prop::sample::select(pieces).prop_map(String::from),
        3 => prop::sample::select(spaces).prop_map(String::from),
        1 => any::<char>().prop_filter("the readers change it", |&c| c != '\0').prop_map(String::from),
    ];
    prop::collection::vec(piece, 0..8).prop_map(|pieces| pieces.concat())
}

fn pulldown(markdown: &str) -> String {
    use pulldown_cmark::{Options, Parser, html};
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES;
    let mut found = String::new();
    html::push_html(&mut found, Parser::new_ext(markdown, options));
    found
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
}

fn comrak(markdown: &str) -> String {
    let mut options = comrak::Options::default();
    options.extension.table = true;
    options.extension.strikethrough = true;
    options.extension.tasklist = true;
    options.extension.footnotes = true;
    options.extension.autolink = true;
    options.render.r#unsafe = true;
    let found = comrak::markdown_to_html(markdown, &options);
    found
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
}

type Reader = (&'static str, fn(&str) -> String);

const READERS: [Reader; 2] = [("pulldown-cmark", pulldown), ("comrak", comrak)];

const BREAKS: [char; 6] = ['\n', '\u{b}', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}'];

/// The text in HTML, without line breaks if it is for one line.
fn html(text: &str, is_line: bool) -> String {
    let lines = text.replace("\r\n", "\n").replace('\r', "\n");
    let lines = if is_line {
        lines.replace(BREAKS, " ")
    } else {
        lines
    };
    lines
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The readers see the same document as with a word there, and in the place of the word, this HTML.
fn same(document: &str, written: &str, html: &str) -> Result<(), TestCaseError> {
    const WORD: &str = "qwerty";
    for (name, read) in READERS {
        let found = read(&document.replace("{}", written));
        let expected = read(&document.replace("{}", WORD)).replace(WORD, html);
        prop_assert_eq!(found, expected, "{} {:?} {:?}", name, document, written);
    }
    Ok(())
}

/// Where a text can go, with what a program writes around it.
const PLACES: [&str; 26] = [
    "a\n\n{}\n\nb",
    "a\n{}\nb",
    "| a |\n{}\nb",
    "a {} b",
    "a{}b",
    "1{} b",
    "- {}\n- b",
    "1. {}\n",
    "- [ ] {}\n",
    "> {}\n> b",
    "# {}\n\nb",
    "## {} ##\n",
    "a\n\n{}\n===\n",
    "| a | b |\n|---|---|\n| {} | b |\n| c | d |\n",
    "a | b\n---|---\n{} | b\nc | d\n",
    "a **{}** b",
    "a _{}_ b",
    "a *{}* b",
    "a ~~{}~~ b",
    "a [{}](/b) c",
    "a ![{}](/b) c",
    "a {}[b](/c)",
    "[b](/c){} a",
    "a `b`{}`c` d",
    "a <b>{}</b> c",
    "[a]: /b\n\n[a] {} [a]\n",
];

/// The ones that at random are found only once in thousands.
#[test]
fn rare_ones() {
    for written in [" * a", "a * ", " ~  ;", "a ~ ", " * ", "  * a *  "] {
        for place in PLACES {
            same(place, &text(written).to_string(), &html(written, true)).unwrap();
        }
    }
    for written in [
        "]:", "a]: b", r"\[a]:", r"\\[a]:", "[a]: b", "[a] b]:", "a[0]:", "a]b]:", "`]:",
    ] {
        let expected = format!("<code>{}</code>", html(written, true));
        same("[{}](/b)", &code(written).to_string(), &expected).unwrap();
        same(
            "[{}](/b) | a\n---|---\n",
            &code_in_cell(written).to_string(),
            &expected,
        )
        .unwrap();
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1_000))]

    #[test]
    fn any_text_is_the_same(written in any_text(), other in any_text()) {
        for place in PLACES {
            // Without anything, the program writes other marks, as in `****`. And with a letter before the `@`, it is the program
            // that writes an address.
            let is_address = written.starts_with('@') && matches!(place, "a{}b" | "1{} b");
            if !written.is_empty() && !is_address {
                same(place, &text(&written).to_string(), &html(&written, true))?;
            }
        }
        if !written.is_empty() && !other.is_empty() {
            let both = format!("{} {}", text(&written), text(&other));
            same("a {} b", &both, &html(&format!("{written}\u{1}{other}"), true).replace('\u{1}', " "))?;
        }
    }

    #[test]
    fn any_code_is_the_same(written in any_text()) {
        prop_assume!(!written.is_empty());
        let expected = format!("<code>{}</code>", html(&written, true));
        for place in ["a\n\n{}\n\nb", "a {} b", "- {}\n", "# {}\n", "[{}](/b)", "**{}**", "a\n{}\nb"] {
            same(place, &code(&written).to_string(), &expected)?;
        }
        for place in ["| a | b |\n|---|---|\n| {} | b |\n| c | d |\n", "a | b\n---|---\n{} | b\nc | d\n"] {
            same(place, &code_in_cell(&written).to_string(), &expected)?;
        }
    }

    #[test]
    fn any_block_is_the_same(written in any_text(), language in "[a-z+#-]{0,5}") {
        let mut lines = html(&written, false);
        if !lines.is_empty() && !lines.ends_with('\n') {
            lines.push('\n');
        }
        for (name, read) in READERS {
            let block = code_block(&language, &written);
            let found = read(&format!("a
{block}
b"));
            let class = if language.is_empty() { String::new() } else { format!(" class=\"language-{language}\"") };
            prop_assert_eq!(found, format!("<p>a</p>\n<pre><code{class}>{lines}</code></pre>\n<p>b</p>\n"), "{} {}", name, block);
        }
    }

    #[test]
    fn any_url_is_the_same(written in any_text()) {
        for (name, read) in READERS {
            for (start, end) in [("a [b](", ") c"), ("a [b](", " \"t\") c"), ("| [b](", ") |\n|---|\n")] {
                let found = read(&format!("{start}{}{end}", url(&written)));
                let (_, link) = found.split_once("<a href=\"").expect("a link");
                let (link, rest) = link.split_once('"').unwrap();
                prop_assert!(rest.contains(">b</a>") && !link.contains('<'), "{} {}", name, found);
                prop_assert_eq!(bytes(&link.replace("&amp;", "&")), bytes(&written), "{} {}", name, found);
            }
        }
    }
}

/// The bytes of an address, without the `%20` and the others.
fn bytes(url: &str) -> Vec<u8> {
    let mut found = Vec::new();
    let mut rest = url;
    while let Some(c) = rest.chars().next() {
        let digits = rest
            .get(1..3)
            .filter(|digits| c == '%' && digits.bytes().all(|b| b.is_ascii_hexdigit()));
        let size = if let Some(digits) = digits {
            found.push(u8::from_str_radix(digits, 16).unwrap());
            3
        } else {
            found.extend(c.encode_utf8(&mut [0; 4]).bytes());
            c.len_utf8()
        };
        rest = &rest[size..];
    }
    found
}

/// The usual ways are not the same, so these tests do see it.
#[test]
fn the_tests_see_the_errors() {
    for (place, written, text) in [
        ("a\n\n{}\n\nb", "1986. A year", "1986. A year"),
        ("a\n\n{}\n\nb", "~~~", "~~~"),
        ("| a |\n|---|\n| {} |\n", "a|b", "a|b"),
        ("a {} b", "<b>", "<b>"),
        ("a {} b", "&copy;", "&copy;"),
        ("a {} b", "www.a.mx", "www.a.mx"),
    ] {
        assert!(
            same(place, written, &html(text, true)).is_err(),
            "{written}"
        );
    }
    let _: Escaped = text("");
}
