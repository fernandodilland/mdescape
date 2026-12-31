# mdescape

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/mdescape?style=social&logo=rust)](https://crates.io/crates/mdescape)
[![crates.io downloads](https://img.shields.io/crates/d/mdescape?style=social&logo=rust)](https://crates.io/crates/mdescape)
[![docs.rs](https://img.shields.io/docsrs/mdescape?style=social&logo=docsdotrs)](https://docs.rs/mdescape)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/mdescape/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/mdescape/actions/workflows/ci.yml)

どんなテキストでも、内容を変えずに Markdown に入れます。段落、表、コード、コードブロック、リンクに対応します。

レポートや GitHub のコメント、変更履歴など、Markdown を書くプログラムは、自分が書いたのではない名前やパス、エラーメッセージをその中に入れます。`1986. A great year` はリストになって年が消え、`~~~` はその後のすべてをコードに変え、`|` があると表が崩れます。規則は場所ごとに違うので、記号の一覧が一つあるだけでは、すべての場所には対応できません。

独立したライブラリです。GitHub、CommonMark、`comrak`、ここに挙げるほかのパーサーの一部ではありません。

## 使い方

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

| 関数 | 使う場所 |
|---|---|
| `text` | 段落、見出し、リスト、表のセル、リンクや画像のテキスト |
| `code` | インラインコード。バッククォートも書きます |
| `code_in_cell` | 表の中のインラインコード |
| `code_block` | 複数行のコード。言語も付けます |
| `url` | リンクや画像の `(` と `)` の間 |

- `- `、`**`、`|` などの記号はプログラムが書き、その間に入るものをこれらの関数が書きます。
- `\` が付くのは、それがないと何かが変わりうるところだけです。`snake_case`、`2 * 3`、`C:\dir` はそのままです。`text` には、後に何が続くのかも、表の中なのかどうかも分かりません。そのため、`wow!` は `wow\!` になり（後にリンクが続くと、画像になってしまうからです）、`a|b` は `a\|b` になります。
- `String` は作りません。`format!`、`write!`、`to_string` で使うためのものです。
- 改行は空白になります。Markdown でもそう表示されるからです。ただし、`code_block` は別です。行を分けて表示したいときは、表の中でも、次のようにします。

```rust
let lines: Vec<_> = message.lines().map(|line| text(line).to_string()).collect();
lines.join("<br>")
```

## よくある方法の結果

難しい断片から作ったテキストを、種類ごとに 2,000 件用意し、変わってしまう割合を調べました。[ways.rs](../examples/ways.rs) が出力する内容です。

| | そのまま | よくある記号の一覧 | `comrak` | mdescape |
|---|--:|--:|--:|--:|
| 単語 | 2% | 0% | 0% | 0% |
| コードの中の名前 | 54% | 46% | 0% | 0% |
| パスとアドレス | 69% | 52% | 24% | 0% |
| リストや見出しの始まりになるもの | 82% | 31% | 10% | 0% |
| 表の中の複数行 | 69% | 51% | 37% | 0% |

| | よくある方法 | mdescape |
|---|--:|--:|
| インラインコード | 51% | 0% |
| 表の中のコード | 60% | 0% |
| コードブロック | 8% | 0% |
| リンクのアドレス | 71% | 0% |

よくある一覧とは、``\`*_{}[]()#+-.!|`` のことです。`comrak` は、その関数 `escape_commonmark_inline` のことで、CommonMark の段落のために作られています。ここでは、GitHub の表やリンクとしても、両端に空白がある状態でも、テキストを読んでいます。すでに [comrak](https://crates.io/crates/comrak) を使っているなら、段落にはよい選択肢です。

## このクレートがしないこと

- HTML もアドレスも無害化しません。`javascript:alert(1)` もアドレスです。ほかの人が書くものなら、先に確認してください。
- GitHub は、メールアドレスを必ずリンクにし、`@name`、`#123`、`:smile:`、`$x$` も変えます。`\` では防げません。`code` なら防げます。
- `<td>` のような HTML タグの間のテキスト、ファイルの先頭に置くデータ（フロントマター）、Telegram、Slack、Discord の Markdown には向きません。
- まれな二種類のコードは `<code>` で書きます。バッククォートだけでは足りないからです。一つは、表の中で `\|` を含むコード、もう一つは、`]:` を含み、その前に `[` がないコードです。
- `|` が入るかもしれない見出しは、`## ` で書いてください。下に `---` の行を置く書き方は、表として読まれることもあります。
- U+0000 という文字は Markdown に入れられません。パーサーはそれを `�` に置き換えます。
- 二つのコードの間や、単語と `**` または `@` の間には、何かを入れてください。そうしないと、Markdown では別の意味になります。

## テスト方法

- 六つのパーサーが、文書の中の 26 か所で、同じテキストを読み取ります。`pulldown-cmark` と `comrak` は、テストの中で、毎回 1,000 件のランダムなテキストを使います。GitHub のもの（`cmark-gfm`）、CommonMark のリファレンス実装、`markdown-it`、`micromark` では、12,000 件のテキスト、つまり 1,812,000 件の文書を使いました。違いがあったのは、`//::` のような、ごく一部のあり得ないアドレスだけです。パーサーの一つが、それを独自の形で書き出します。
- 同じテストは、よくある方法では失敗します。

[CommonMark 0.31.2](https://spec.commonmark.org/0.31.2/) と [GitHub の仕様](https://github.github.com/gfm/)に従います。

## サポートする最小の Rust バージョン

Rust 1.88 です。依存クレートはなく、標準ライブラリも必要ありません。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/mdescape/discussions) をご利用ください。

## ライセンス

[mdescape](https://github.com/fernandodilland/mdescape) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
