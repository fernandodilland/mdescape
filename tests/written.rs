//! What is written exactly.

use mdescape::{code, code_block, code_in_cell, text, url};

#[test]
fn only_what_is_needed() {
    // As it is.
    for same in [
        "",
        "Plain words, with (signs): \"a\", 'b'; 50%, $5 / 2 = {c}^d?",
        "snake_case and имя_файла",
        "2 * 3 * 4 ~ 5",
        "a < b > c -> d",
        "version 1.5, item 2) and 3.",
        "-5 +5 #5 =5 :-) .gitignore",
        "#5",
        "=5",
        "1.5 kg",
        "www)",
        "ana@ b",
        "a - b + c # d = e",
        "AT&T and R&D.",
        "wait! now",
        r"C:\dir\sub",
        "@ana a @ b",
        "time 10:30 a:/b",
        "1234567890. a",
    ] {
        assert_eq!(text(same).to_string(), same);
    }
    for (plain, written) in [
        ("`a`", r"\`a\`"),
        ("[a](b)", r"\[a\](b)"),
        ("a|b", r"a\|b"),
        ("*a*", r"\*a\*"),
        (" * ~  a ~ * ", r"&#32;\* ~  a ~ \*&#32;"),
        ("a* b", r"a\* b"),
        ("~~a", r"\~\~a"),
        ("_a_b", r"\_a_b"),
        ("Ⓐ_a", r"Ⓐ\_a"),
        ("<b> <3", r"\<b> \<3"),
        ("a <", r"a \<"),
        ("&amp; &x &#35;", r"\&amp; &x \&#35;"),
        ("AT&T", r"AT\&T"),
        ("wow!", r"wow\!"),
        // A `\` before a sign, a space or the end.
        (r"\* \_ a\", r"\\\* \\\_ a\\"),
        ("a\\ b", r"a\\ b"),
        // Only at the start.
        ("> a > b", r"\> a > b"),
        ("^1 ^2", r"\^1 ^2"),
        ("# a # b", r"\# a # b"),
        ("##", r"\##"),
        ("- a - b", r"\- a - b"),
        ("---", r"\---"),
        ("-:", r"\-:"),
        (":-", r":\-"),
        ("+ a", r"\+ a"),
        ("+++", r"\+++"),
        ("===", r"\==="),
        ("1. a 2. b", r"1\. a 2. b"),
        ("1986)", r"1986\)"),
        (". a", r"\. a"),
        // Only at the end of a title.
        ("a ##", r"a \##"),
        ("a#", "a#"),
        // The addresses.
        ("http://a.mx", r"http\://a.mx"),
        ("www.a.mx Www.b.mx", r"www\.a.mx Www\.b.mx"),
        ("a.b@c.mx", r"a.b\@c.mx"),
        ("a-@c.mx", r"a-\@c.mx"),
        // The spaces of the sides, and the lines.
        (" ", "&#32;"),
        ("  a  ", "&#32; a &#32;"),
        ("\ta\u{a0}", "&#9;a&#160;"),
        ("a\nb\r\nc\rd\u{85}e\u{2028}", "a b c d e&#32;"),
        ("\r\na\r\n", "&#32;a&#32;"),
        ("a\n\n- b", "a  - b"),
    ] {
        assert_eq!(text(plain).to_string(), written, "{plain:?}");
    }
}

/// If the time went with the square of the size, this would not end.
#[test]
fn long_ones() {
    const SIZE: usize = 1_000_000;
    let row = "#".repeat(SIZE);
    assert_eq!(text(&row).to_string().len(), SIZE + 1);
    for piece in ["# ", "&a", "*", "[]:", "` ", "= ", r"\|"] {
        let long = piece.repeat(SIZE / piece.len());
        assert!(text(&long).to_string().len() >= long.len());
        assert!(code(&long).to_string().len() >= long.len());
        assert!(code_in_cell(&long).to_string().len() >= long.len());
        assert!(url(&long).to_string().len() >= long.len());
    }
}

#[test]
fn pieces_of_code() {
    for (plain, written) in [
        ("", ""),
        ("a*b", "`a*b`"),
        (r"a\", r"`a\`"),
        ("a`b``c", "```a`b``c```"),
        ("`a", "`` `a ``"),
        ("a`", "`` a` ``"),
        (" a", "` a`"),
        (" a ", "`  a  `"),
        ("\na\r\n", "`  a  `"),
        ("  ", "`  `"),
        ("a\r\nb\rc\u{2029}", "`a b c `"),
    ] {
        assert_eq!(code(plain).to_string(), written, "{plain:?}");
        assert_eq!(code_in_cell(plain).to_string(), written, "{plain:?}");
    }
    for (plain, written) in [
        ("]:", r"<code>\]:</code>"),
        (r"\[a]: b", r"<code>\\\[a\]: b</code>"),
        ("[a]: b", "`[a]: b`"),
        ("a[0]:", "`a[0]:`"),
        ("a] :", "`a] :`"),
    ] {
        assert_eq!(code(plain).to_string(), written, "{plain:?}");
        assert_eq!(code_in_cell(plain).to_string(), written, "{plain:?}");
    }
    assert_eq!(code(r"a|b\|c").to_string(), r"`a|b\|c`");
    assert_eq!(code_in_cell("a|b||").to_string(), r"`a\|b\|\|`");
    assert_eq!(code_in_cell(r"*a\|b").to_string(), r"<code>\*a\\\|b</code>");
}

#[test]
fn blocks() {
    for (language, plain, written) in [
        ("", "", "```\n```"),
        ("rust", "a", "```rust\na\n```"),
        ("rust", "a\r\n", "```rust\na\n```"),
        ("", "a\r\rb\r", "```\na\n\nb\n```"),
        ("", "a\n\n", "```\na\n\n```"),
        ("", "a `` b", "```\na `` b\n```"),
        ("", "a ``` b", "````\na ``` b\n````"),
        (" a`b\nc&d\\ ", "~~~", "```a&#96;b c&#38;d&#92;\n~~~\n```"),
    ] {
        assert_eq!(code_block(language, plain).to_string(), written);
    }
}

#[test]
fn addresses() {
    for (plain, written) in [
        ("", "<>"),
        (
            "https://a.mx/b_c?d=1&e=[2]#f*",
            "https://a.mx/b_c?d=1&e=[2]#f*",
        ),
        ("/año/文.pdf", "/año/文.pdf"),
        ("/a b\n%20", "/a%20b%0A%20"),
        ("a\u{a0}`\u{7f}", "a%C2%A0%60%7F"),
        (r"(a)\<b>|", r"\(a\)\\\<b\>\|"),
        ("a&copy;b&c", "a&amp;copy;b&c"),
    ] {
        assert_eq!(url(plain).to_string(), written, "{plain:?}");
    }
}
