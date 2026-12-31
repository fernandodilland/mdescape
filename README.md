# mdescape

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/mdescape?style=social&logo=rust)](https://crates.io/crates/mdescape)
[![crates.io downloads](https://img.shields.io/crates/d/mdescape?style=social&logo=rust)](https://crates.io/crates/mdescape)
[![docs.rs](https://img.shields.io/docsrs/mdescape?style=social&logo=docsdotrs)](https://docs.rs/mdescape)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/mdescape/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/mdescape/actions/workflows/ci.yml)

Puts any text in Markdown without changing it: in a paragraph, a table, code, a code block or a link.

A program that writes Markdown, such as a report, a comment on GitHub or a changelog, puts in it names, paths and error messages
that it did not write. `1986. A great year` is now a list and loses the year, `~~~` makes code of all that follows, and a `|` breaks
the table. Each place has other rules, and one list of signs for all of them does not work.

It is independent: it is not a part of GitHub, CommonMark, `comrak` or the other readers named here.

## Usage

```sh
cargo add mdescape
```

```rust
use mdescape::{code, code_block, code_in_cell, text, url};

format!("- {}", text("1986. A *great* year"));     // - 1986\. A \*great\* year
format!("Use {}.", code("a`b"));                    // Use ``a`b``.
format!("| {} |", code_in_cell("a|b"));             // | `a\|b` |
format!("[{}]({})", text("[1]"), url("/my file"));  // [\[1\]](/my%20file)
code_block("md", "```\na\n```");                    // with four backticks
```

| Function | Where |
|---|---|
| `text` | A paragraph, a title, a list, a cell of a table, the text of a link or of an image |
| `code` | Code in a line. It writes the backticks |
| `code_in_cell` | The same, in a table |
| `code_block` | Lines of code, with their language |
| `url` | Between the `(` and the `)` of a link or an image |

- The program writes the marks, such as `- `, `**` or `|`, and these functions write what goes between them.
- There is a `\` only where something can change without it. `snake_case`, `2 * 3` and `C:\dir` stay as they are. `text` does not
  know what goes after it or if it is in a table, so `wow!` is `wow\!` (a link after it would be an image) and `a|b` is `a\|b`.
- They do not make a `String`: they are for `format!`, `write!` or `to_string`.
- A line break is a space, which is how Markdown shows it, except in `code_block`. For each line apart, also in a table:

```rust
let lines: Vec<_> = message.lines().map(|line| text(line).to_string()).collect();
lines.join("<br>")
```

## How the usual ways go

How many texts change, of 2,000 of each kind made of difficult pieces. It is what [ways.rs](examples/ways.rs) prints:

| | As it is | The usual list of signs | `comrak` | mdescape |
|---|--:|--:|--:|--:|
| Words | 2 % | 0 % | 0 % | 0 % |
| Names of code | 54 % | 46 % | 0 % | 0 % |
| Paths and addresses | 69 % | 52 % | 24 % | 0 % |
| What starts a list or a title | 82 % | 31 % | 10 % | 0 % |
| Some lines, in a table | 69 % | 51 % | 37 % | 0 % |

| | The usual way | mdescape |
|---|--:|--:|
| Code in a line | 51 % | 0 % |
| Code in a table | 60 % | 0 % |
| A block of code | 8 % | 0 % |
| The address of a link | 71 % | 0 % |

The usual list is ``\`*_{}[]()#+-.!|``. `comrak` is its function `escape_commonmark_inline`, which is made for a paragraph of
CommonMark. Here the text is also read with the tables and links of GitHub, and with spaces at its sides. If you already use
[comrak](https://crates.io/crates/comrak), it is a good option for paragraphs.

## What it does not do

- It does not clean HTML or addresses. `javascript:alert(1)` is also an address: look at it before, if other people write it.
- GitHub makes a link of an e-mail address in any case, and it also changes `@name`, `#123`, `:smile:` and `$x$`. A `\` does not
  stop that. `code` does.
- It is not for text between HTML tags such as `<td>`, for a front matter, or for the Markdown of Telegram, Slack or Discord.
- Two rare codes are written with `<code>`, because backticks are not enough there: one with `\|` in a table, and one with `]:` and
  no `[` before it.
- Write a title that can have a `|` with `## `, and not with a line of `---` below it, which can also be read as a table.
- The character U+0000 cannot be in Markdown: the readers change it to `�`.
- Put something between two pieces of code, or between a word and a `**` or an `@`. Without that, Markdown sees something else.

## How it was checked

- Six readers see the same text, in 26 places of a document: `pulldown-cmark` and `comrak`, in the tests, with 1,000 texts at
  random each time; and the one of GitHub (`cmark-gfm`), the reference of CommonMark, `markdown-it` and `micromark`, with
  12,000 texts, which are 1,812,000 documents. The only difference is in a few addresses that are not possible, such as `//::`,
  which one of them writes in its own way.
- The same tests fail with the usual ways.

It follows [CommonMark 0.31.2](https://spec.commonmark.org/0.31.2/) and the
[specification of GitHub](https://github.github.com/gfm/).

## Minimum supported Rust version

Rust 1.88. It has no dependencies, and does not need the standard library.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/mdescape/discussions) for questions.

## License

[mdescape](https://github.com/fernandodilland/mdescape) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
