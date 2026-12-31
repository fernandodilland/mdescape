# mdescape

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/mdescape?style=social&logo=rust)](https://crates.io/crates/mdescape)
[![crates.io downloads](https://img.shields.io/crates/d/mdescape?style=social&logo=rust)](https://crates.io/crates/mdescape)
[![docs.rs](https://img.shields.io/docsrs/mdescape?style=social&logo=docsdotrs)](https://docs.rs/mdescape)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/mdescape/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/mdescape/actions/workflows/ci.yml)

把任意文本放进 Markdown，内容不会改变：可以放在段落、表格、代码、代码块或链接中。

用来写 Markdown 的程序（例如写报告、GitHub 评论或更新日志），会在其中放进一些不是它自己写的名称、路径和错误消息。`1986. A great year` 会变成列表，年份也丢了；`~~~` 会把后面的所有内容变成代码；一个 `|` 会弄乱表格。每个位置的规则都不同，只靠一份符号清单应付不了所有位置。

它是独立的：不是 GitHub、CommonMark、`comrak` 或这里提到的其他解析器的一部分。

## 用法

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

| 函数 | 用在哪里 |
|---|---|
| `text` | 段落、标题、列表、表格单元格、链接或图片的文本 |
| `code` | 行内代码。反引号也由它来写 |
| `code_in_cell` | 同上，用在表格中 |
| `code_block` | 多行代码，并带上语言 |
| `url` | 链接或图片的 `(` 和 `)` 之间 |

- 标记由程序来写，例如 `- `、`**` 或 `|`，这些函数写的是标记之间的内容。
- 只有在不加 `\` 就可能改变内容的地方，才会加上它。`snake_case`、`2 * 3` 和 `C:\dir` 保持不变。`text` 不知道后面是什么，也不知道自己是否在表格中，所以 `wow!` 会变成 `wow\!`（如果后面是链接，就会成为图片），`a|b` 会变成 `a\|b`。
- 它们不生成 `String`：它们用于 `format!`、`write!` 或 `to_string`。
- 换行会变成空格，因为 Markdown 就是这样显示的，`code_block` 除外。如果要让每一行分开显示，在表格中也一样，可以这样写：

```rust
let lines: Vec<_> = message.lines().map(|line| text(line).to_string()).collect();
lines.join("<br>")
```

## 常见做法的结果

用棘手的片段拼成文本，每类 2,000 段，看有多少会改变。这是 [ways.rs](../examples/ways.rs) 输出的结果：

| | 原样写入 | 常见的符号清单 | `comrak` | mdescape |
|---|--:|--:|--:|--:|
| 单词 | 2% | 0% | 0% | 0% |
| 代码中的名称 | 54% | 46% | 0% | 0% |
| 路径和地址 | 69% | 52% | 24% | 0% |
| 会成为列表或标题开头的内容 | 82% | 31% | 10% | 0% |
| 表格中的多行文本 | 69% | 51% | 37% | 0% |

| | 常见做法 | mdescape |
|---|--:|--:|
| 行内代码 | 51% | 0% |
| 表格中的代码 | 60% | 0% |
| 代码块 | 8% | 0% |
| 链接的地址 | 71% | 0% |

常见的清单是 ``\`*_{}[]()#+-.!|``。`comrak` 指的是它的函数 `escape_commonmark_inline`，这个函数是为 CommonMark 的段落编写的。在这里，文本还会按 GitHub 的表格和链接来读取，也会在两端带有空格的情况下读取。如果你已经在用 [comrak](https://crates.io/crates/comrak)，对段落来说，它是不错的选择。

## 它不做什么

- 它不清理 HTML，也不清理地址。`javascript:alert(1)` 也是一个地址：如果是由别人来写，请先检查。
- GitHub 总会把电子邮件地址变成链接，也会改动 `@name`、`#123`、`:smile:` 和 `$x$`。加 `\` 无法阻止，用 `code` 可以。
- 它不适用于 `<td>` 这样的 HTML 标签之间的文本，不适用于文件开头的数据块（front matter），也不适用于 Telegram、Slack 或 Discord 的 Markdown。
- 有两种少见的代码会用 `<code>` 来写，因为在那里只用反引号不够：一种是表格中含有 `\|` 的代码，另一种是含有 `]:` 而前面没有 `[` 的代码。
- 如果标题中可能有 `|`，请用 `## ` 来写，不要在标题下面加一行 `---`，因为那样也可能被读成表格。
- 字符 U+0000 不能出现在 Markdown 中：解析器会把它换成 `�`。
- 在两段代码之间，或者在单词与 `**` 或 `@` 之间，请放点别的内容。否则，Markdown 会理解成别的意思。

## 它是如何检验的

- 六个解析器在文档的 26 个位置上看到的文本都相同：`pulldown-cmark` 和 `comrak` 在测试中运行，每次使用 1,000 段随机文本；GitHub 的解析器（`cmark-gfm`）、CommonMark 的参考实现、`markdown-it` 和 `micromark` 使用 12,000 段文本，也就是 1,812,000 个文档。唯一的差异在于少数几个不可能存在的地址，例如 `//::`，其中一个解析器会按自己的方式来写。
- 用常见做法时，同样的测试会失败。

它遵循 [CommonMark 0.31.2](https://spec.commonmark.org/0.31.2/) 和 [GitHub 的规范](https://github.github.com/gfm/)。

## 最低支持的 Rust 版本

Rust 1.88。它没有依赖项，也不需要标准库。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/mdescape/discussions) 提问。

## 许可证

[mdescape](https://github.com/fernandodilland/mdescape) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
