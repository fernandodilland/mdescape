//! How many texts of each kind change with the usual ways to write them, and with this crate.
//!
//! A text is good if two readers, `pulldown-cmark` and `comrak`, give the HTML that it has to be. The spaces do not count.

use mdescape::{code, code_block, code_in_cell, text, url};

type Way<'a> = (&'a str, fn(&str) -> String);
/// Where the text goes, and the HTML that it has to be.
type Place<'a> = (&'a str, &'a str);

const TEXTS: usize = 2_000;

const PARAGRAPH: Place = ("a\n\n{}\n\nb\n", "<p>a</p><p>{}</p><p>b</p>");
const CELL: Place = (
    "| a | b |\n|---|---|\n| {} | c |\n",
    "<table><thead><tr><th>a</th><th>b</th></tr></thead><tbody><tr><td>{}</td><td>c</td></tr></tbody></table>",
);
const CODE: Place = ("a {} b\n", "<p>a <code>{}</code> b</p>");
const CODE_IN_CELL: Place = (
    "| a | b |\n|---|---|\n| {} | c |\n",
    "<table><thead><tr><th>a</th><th>b</th></tr></thead><tbody><tr><td><code>{}</code></td><td>c</td></tr></tbody></table>",
);
const BLOCK: Place = (
    "a\n\n{}\n\nb\n",
    "<p>a</p><pre><code>{}</code></pre><p>b</p>",
);
const LINK: Place = ("a [b]({}) c\n", "<p>a <a href=\"{}\">b</a> c</p>");

fn main() {
    let ways: [Way; 4] = [
        ("as it is", str::to_owned),
        ("usual list", |text| with_slash(text, "\\`*_{}[]()#+-.!|")),
        ("comrak", comrak::escape_commonmark_inline),
        ("mdescape", |plain| text(plain).to_string()),
    ];
    head("Text", &ways);
    let words = "hello|the file|2026|, |. | |(a)|\"b\"|ñu";
    row("Words", words, PARAGRAPH, &ways);
    let names = "foo_bar|Vec<T>|a*b|[0]|`|&amp;|*const u8|_| |x";
    row("Names of code", names, PARAGRAPH, &ways);
    let paths = "C:\\dir\\|https://a.mx/b_c|www.a.mx|<b>|~/a|a-b| |\\";
    row("Paths and addresses", paths, PARAGRAPH, &ways);
    let starts = "# |- |+ |1. |1986. |> |---|~~~|    a|hello";
    row("What starts a list or a title", starts, PARAGRAPH, &ways);
    let lines = "hello|\n|\n\n|- |# | |*";
    row("Some lines, in a table", lines, CELL, &ways);

    let ways = two(|code| format!("`{code}`"), |plain| code(plain).to_string());
    head("Code and links", &ways);
    let codes = "foo|a_b|<b>|x|`|``|```|\\|\n| |~~~";
    row("Code in a line", codes, CODE, &ways);
    let ways = two(
        |code| format!("`{}`", with_slash(code, "|")),
        |plain| code_in_cell(plain).to_string(),
    );
    row("Code in a table", codes, CODE_IN_CELL, &ways);
    let ways = two(
        |code| format!("```\n{code}\n```"),
        |plain| code_block("", plain).to_string(),
    );
    row("A block of code", codes, BLOCK, &ways);
    let ways = two(str::to_owned, |plain| url(plain).to_string());
    let addresses = "https://a.mx/|b_c|(|)| |\\|?x=1&y=2|&copy;|ñ|*";
    row("The address of a link", addresses, LINK, &ways);
}

fn two(usual: fn(&str) -> String, ours: fn(&str) -> String) -> [Way<'static>; 2] {
    [("usual way", usual), ("mdescape", ours)]
}

fn with_slash(text: &str, signs: &str) -> String {
    let mut found = String::new();
    for c in text.chars() {
        if signs.contains(c) {
            found.push('\\');
        }
        found.push(c);
    }
    found
}

fn head(name: &str, ways: &[Way]) {
    print!("\n{name:<30}");
    for (way, _) in ways {
        print!("{way:>12}");
    }
    println!();
}

/// The part of the texts that change, for each way. The texts are up to five of these pieces.
fn row(name: &str, pieces: &str, place: Place, ways: &[Way]) {
    let mut pieces: Vec<_> = pieces.split('|').collect();
    if place.0.starts_with('|') {
        pieces.push("|");
    }
    // A small generator, always with the same numbers.
    let mut state = 77_u64;
    let mut next = |limit: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        usize::try_from(state >> 40).unwrap() % limit
    };
    let mut texts = Vec::new();
    while texts.len() < TEXTS {
        let text: String = (0..=next(5)).map(|_| pieces[next(pieces.len())]).collect();
        if !text.trim().is_empty() {
            texts.push(text);
        }
    }
    print!("{name:<30}");
    for (_, write) in ways {
        let bad = texts
            .iter()
            .filter(|text| !is_good(place, text, &write(text)));
        print!("{:>10} %", (bad.count() * 100).div_ceil(TEXTS));
    }
    println!();
}

fn is_good((markdown, html): Place, plain: &str, written: &str) -> bool {
    let plain = plain
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let expected = same(&html.replace("{}", &plain));
    let markdown = markdown.replace("{}", written);
    [pulldown(&markdown), comrak(&markdown)]
        .iter()
        .all(|found| same(found) == expected)
}

/// The HTML without what the readers write in different ways.
fn same(html: &str) -> String {
    let mut html = html.replace("&quot;", "\"");
    for (from, to) in [("%20", " "), ("%5C", "\\"), ("%C3%B1", "ñ")] {
        html = html.replace(from, to);
    }
    html.split_whitespace().collect()
}

fn pulldown(markdown: &str) -> String {
    use pulldown_cmark::{Options, Parser, html};
    let mut found = String::new();
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    html::push_html(&mut found, Parser::new_ext(markdown, options));
    found
}

fn comrak(markdown: &str) -> String {
    let mut options = comrak::Options::default();
    options.extension.table = true;
    options.extension.strikethrough = true;
    options.extension.autolink = true;
    options.render.r#unsafe = true;
    comrak::markdown_to_html(markdown, &options)
}
