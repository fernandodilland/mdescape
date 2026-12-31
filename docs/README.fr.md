# mdescape

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/mdescape?style=social&logo=rust)](https://crates.io/crates/mdescape)
[![crates.io downloads](https://img.shields.io/crates/d/mdescape?style=social&logo=rust)](https://crates.io/crates/mdescape)
[![docs.rs](https://img.shields.io/docsrs/mdescape?style=social&logo=docsdotrs)](https://docs.rs/mdescape)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/mdescape/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/mdescape/actions/workflows/ci.yml)

Met n'importe quel texte dans du Markdown sans qu'il change : dans un paragraphe, un tableau, du code, un bloc
de code ou un lien.

Un programme qui écrit du Markdown, comme un rapport, un commentaire sur GitHub ou un journal des modifications,
y met des noms, des chemins et des messages d'erreur qui ne viennent pas de lui. `1986. A great year` devient
une liste et perd l'année, `~~~` transforme en code tout ce qui suit, et un `|` casse le tableau. Chaque endroit
a d'autres règles, et une seule liste de signes ne convient pas à tous.

Il est indépendant : il ne fait partie ni de GitHub, ni de CommonMark, ni de `comrak`, ni des autres lecteurs
cités ici.

## Utilisation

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

| Fonction | Où |
|---|---|
| `text` | Un paragraphe, un titre, une liste, une cellule de tableau, le texte d'un lien ou d'une image |
| `code` | Du code au fil du texte. Elle écrit elle-même les accents graves |
| `code_in_cell` | La même chose, dans un tableau |
| `code_block` | Des lignes de code, avec leur langage |
| `url` | Entre le `(` et le `)` d'un lien ou d'une image |

- Le programme écrit les marques, comme `- `, `**` ou `|`, et ces fonctions écrivent ce qui va entre elles.
- Il n'y a une `\` que là où quelque chose peut changer sans elle. `snake_case`, `2 * 3` et `C:\dir` restent
  tels quels. `text` ne sait pas ce qui vient après, ni s'il est dans un tableau : `wow!` devient donc `wow\!`
  (suivi d'un lien, ce serait une image) et `a|b` devient `a\|b`.
- Elles ne créent pas de `String` : elles sont faites pour `format!`, `write!` ou `to_string`.
- Un saut de ligne devient un espace, car c'est ainsi que Markdown l'affiche, sauf dans `code_block`. Pour
  garder chaque ligne à part, même dans un tableau :

```rust
let lines: Vec<_> = message.lines().map(|line| text(line).to_string()).collect();
lines.join("<br>")
```

## Ce que donnent les méthodes habituelles

Combien de textes changent, sur 2 000 de chaque type, faits de morceaux difficiles. C'est ce qu'affiche
[ways.rs](../examples/ways.rs) :

| | Tel quel | La liste de signes habituelle | `comrak` | mdescape |
|---|--:|--:|--:|--:|
| Mots | 2 % | 0 % | 0 % | 0 % |
| Noms de code | 54 % | 46 % | 0 % | 0 % |
| Chemins et adresses | 69 % | 52 % | 24 % | 0 % |
| Ce qui commence une liste ou un titre | 82 % | 31 % | 10 % | 0 % |
| Plusieurs lignes, dans un tableau | 69 % | 51 % | 37 % | 0 % |

| | La méthode habituelle | mdescape |
|---|--:|--:|
| Code au fil du texte | 51 % | 0 % |
| Code dans un tableau | 60 % | 0 % |
| Un bloc de code | 8 % | 0 % |
| L'adresse d'un lien | 71 % | 0 % |

La liste habituelle est ``\`*_{}[]()#+-.!|``. `comrak` désigne sa fonction `escape_commonmark_inline`, faite
pour un paragraphe de CommonMark. Ici, le texte est aussi lu avec les tableaux et les liens de GitHub, et avec
des espaces de chaque côté. Si vous utilisez déjà [comrak](https://crates.io/crates/comrak), c'est une bonne
option pour les paragraphes.

## Ce qu'il ne fait pas

- Il ne nettoie ni le HTML ni les adresses. `javascript:alert(1)` est aussi une adresse : vérifiez-la avant, si
  ce sont d'autres personnes qui l'écrivent.
- GitHub transforme de toute façon une adresse e-mail en lien, et modifie aussi `@name`, `#123`, `:smile:` et
  `$x$`. Une `\` ne l'empêche pas. `code` l'empêche.
- Il n'est pas fait pour du texte entre des balises HTML comme `<td>`, pour les données placées au début d'un
  fichier (front matter), ni pour le Markdown de Telegram, Slack ou Discord.
- Deux codes rares sont écrits avec `<code>`, car les accents graves n'y suffisent pas : un code avec `\|` dans
  un tableau, et un code avec `]:` sans `[` avant.
- Écrivez avec `## ` un titre qui peut contenir un `|`, et non avec une ligne de `---` en dessous, qui peut
  aussi être lue comme un tableau.
- Le caractère U+0000 ne peut pas se trouver dans du Markdown : les lecteurs le remplacent par `�`.
- Mettez quelque chose entre deux morceaux de code, ou entre un mot et un `**` ou un `@`. Sans cela, Markdown
  comprend autre chose.

## Comment il a été vérifié

- Six lecteurs voient le même texte, à 26 endroits d'un document : `pulldown-cmark` et `comrak`, dans les tests,
  avec 1 000 textes aléatoires à chaque fois ; et celui de GitHub (`cmark-gfm`), celui de référence de
  CommonMark, `markdown-it` et `micromark`, avec 12 000 textes, soit 1 812 000 documents. La seule différence
  concerne quelques adresses impossibles, comme `//::`, que l'un d'eux écrit à sa façon.
- Les mêmes tests échouent avec les méthodes habituelles.

Il suit [CommonMark 0.31.2](https://spec.commonmark.org/0.31.2/) et la [spécification de
GitHub](https://github.github.com/gfm/).

## Version minimale de Rust prise en charge

Rust 1.88. Il n'a aucune dépendance, et n'a pas besoin de la bibliothèque standard.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus. Lisez d'abord
[CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/mdescape/discussions) pour vos questions.

## Licence

[mdescape](https://github.com/fernandodilland/mdescape) est distribué sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
