# mdescape

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/mdescape?style=social&logo=rust)](https://crates.io/crates/mdescape)
[![crates.io downloads](https://img.shields.io/crates/d/mdescape?style=social&logo=rust)](https://crates.io/crates/mdescape)
[![docs.rs](https://img.shields.io/docsrs/mdescape?style=social&logo=docsdotrs)](https://docs.rs/mdescape)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/mdescape/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/mdescape/actions/workflows/ci.yml)

Setzt beliebigen Text in Markdown ein, ohne dass er sich verändert: in einen Absatz, eine Tabelle, Code, einen
Codeblock oder einen Link.

Ein Programm, das Markdown schreibt, etwa einen Bericht, einen Kommentar auf GitHub oder ein Changelog, setzt
darin Namen, Pfade und Fehlermeldungen ein, die nicht von ihm stammen. `1986. A great year` wird zu einer Liste
und verliert das Jahr, `~~~` macht alles, was folgt, zu Code, und ein `|` zerstört die Tabelle. Jede Stelle hat
andere Regeln, und eine einzige Liste von Zeichen reicht nicht für alle.

Es ist unabhängig: Es ist kein Teil von GitHub, CommonMark, `comrak` oder den anderen hier genannten Parsern.

## Verwendung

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

| Funktion | Wo |
|---|---|
| `text` | Ein Absatz, eine Überschrift, eine Liste, eine Tabellenzelle, der Text eines Links oder eines Bildes |
| `code` | Code im Text. Die Backticks schreibt sie selbst |
| `code_in_cell` | Dasselbe, in einer Tabelle |
| `code_block` | Codezeilen, mit ihrer Sprache |
| `url` | Zwischen dem `(` und dem `)` eines Links oder eines Bildes |

- Das Programm schreibt die Markdown-Zeichen, etwa `- `, `**` oder `|`, und diese Funktionen schreiben, was
  dazwischen steht.
- Ein `\` steht nur dort, wo sich ohne ihn etwas ändern kann. `snake_case`, `2 * 3` und `C:\dir` bleiben, wie
  sie sind. `text` weiß nicht, was danach kommt oder ob es in einer Tabelle steht, deshalb wird `wow!` zu
  `wow\!` (mit einem Link dahinter wäre es ein Bild) und `a|b` zu `a\|b`.
- Sie erzeugen keinen `String`: Sie sind für `format!`, `write!` oder `to_string` gedacht.
- Ein Zeilenumbruch wird zu einem Leerzeichen, denn so zeigt ihn Markdown an, außer in `code_block`. Soll jede
  Zeile für sich stehen, auch in einer Tabelle:

```rust
let lines: Vec<_> = message.lines().map(|line| text(line).to_string()).collect();
lines.join("<br>")
```

## Wie die üblichen Wege abschneiden

So viele von je 2.000 Texten jeder Art, die aus schwierigen Stücken bestehen, verändern sich. Das gibt
[ways.rs](../examples/ways.rs) aus:

| | So, wie er ist | Die übliche Liste von Zeichen | `comrak` | mdescape |
|---|--:|--:|--:|--:|
| Wörter | 2 % | 0 % | 0 % | 0 % |
| Namen aus Code | 54 % | 46 % | 0 % | 0 % |
| Pfade und Adressen | 69 % | 52 % | 24 % | 0 % |
| Was eine Liste oder eine Überschrift beginnt | 82 % | 31 % | 10 % | 0 % |
| Mehrere Zeilen, in einer Tabelle | 69 % | 51 % | 37 % | 0 % |

| | Der übliche Weg | mdescape |
|---|--:|--:|
| Code im Text | 51 % | 0 % |
| Code in einer Tabelle | 60 % | 0 % |
| Ein Codeblock | 8 % | 0 % |
| Die Adresse eines Links | 71 % | 0 % |

Die übliche Liste ist ``\`*_{}[]()#+-.!|``. Mit `comrak` ist dessen Funktion `escape_commonmark_inline` gemeint,
die für einen Absatz in CommonMark gemacht ist. Hier wird der Text auch mit den Tabellen und Links von GitHub
gelesen und mit Leerzeichen an den Rändern. Benutzt du [comrak](https://crates.io/crates/comrak) schon, ist es
für Absätze eine gute Wahl.

## Was es nicht macht

- Es säubert weder HTML noch Adressen. `javascript:alert(1)` ist auch eine Adresse: Sieh sie dir vorher an, wenn
  andere Leute sie schreiben.
- GitHub macht aus einer E-Mail-Adresse in jedem Fall einen Link und verändert auch `@name`, `#123`, `:smile:`
  und `$x$`. Ein `\` verhindert das nicht. `code` schon.
- Es ist nicht für Text zwischen HTML-Tags wie `<td>` gedacht, nicht für die Daten am Anfang einer Datei (Front
  Matter) und nicht für das Markdown von Telegram, Slack oder Discord.
- Zwei seltene Fälle von Code werden mit `<code>` geschrieben, weil Backticks dort nicht reichen: Code mit `\|`
  in einer Tabelle und Code mit `]:` ohne ein `[` davor.
- Schreib eine Überschrift, die ein `|` enthalten kann, mit `## ` und nicht mit einer Zeile aus `---` darunter,
  die auch als Tabelle gelesen werden kann.
- Das Zeichen U+0000 kann in Markdown nicht stehen: Die Parser ersetzen es durch `�`.
- Setz etwas zwischen zwei Stücke Code oder zwischen ein Wort und ein `**` oder ein `@`. Sonst versteht Markdown
  etwas anderes.

## Wie es geprüft wurde

- Sechs Parser sehen denselben Text, an 26 Stellen eines Dokuments: `pulldown-cmark` und `comrak`, in den Tests,
  mit jedes Mal 1.000 zufälligen Texten; und der von GitHub (`cmark-gfm`), der Referenz-Parser von CommonMark,
  `markdown-it` und `micromark`, mit 12.000 Texten, das sind 1.812.000 Dokumente. Der einzige Unterschied liegt
  bei ein paar unmöglichen Adressen wie `//::`, die einer von ihnen auf seine eigene Art schreibt.
- Dieselben Tests schlagen mit den üblichen Wegen fehl.

Es folgt [CommonMark 0.31.2](https://spec.commonmark.org/0.31.2/) und der [Spezifikation von
GitHub](https://github.github.com/gfm/).

## Minimal unterstützte Rust-Version

Rust 1.88. Es hat keine Abhängigkeiten und braucht die Standardbibliothek nicht.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst [CONTRIBUTING.md](../CONTRIBUTING.md) und
nutze die [Discussions](https://github.com/fernandodilland/mdescape/discussions) für Fragen.

## Lizenz

[mdescape](https://github.com/fernandodilland/mdescape) wird unter der [MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
