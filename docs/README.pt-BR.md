# mdescape

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/mdescape?style=social&logo=rust)](https://crates.io/crates/mdescape)
[![crates.io downloads](https://img.shields.io/crates/d/mdescape?style=social&logo=rust)](https://crates.io/crates/mdescape)
[![docs.rs](https://img.shields.io/docsrs/mdescape?style=social&logo=docsdotrs)](https://docs.rs/mdescape)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/mdescape/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/mdescape/actions/workflows/ci.yml)

Coloca qualquer texto em Markdown sem que ele mude: em um parágrafo, uma tabela, código, um bloco de código ou
um link.

Um programa que escreve Markdown, como um relatório, um comentário no GitHub ou um changelog, coloca nele nomes,
caminhos e mensagens de erro que ele não escreveu. `1986. A great year` vira uma lista e perde o ano, `~~~`
transforma em código tudo o que vem depois, e um `|` quebra a tabela. Cada lugar tem outras regras, e uma única
lista de sinais não serve para todos eles.

É independente: não faz parte do GitHub, do CommonMark, do `comrak` nem dos outros leitores citados aqui.

## Uso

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

| Função | Onde |
|---|---|
| `text` | Um parágrafo, um título, uma lista, uma célula de tabela, o texto de um link ou de uma imagem |
| `code` | Código no meio do texto. Ela mesma escreve as crases |
| `code_in_cell` | O mesmo, em uma tabela |
| `code_block` | Linhas de código, com a sua linguagem |
| `url` | Entre o `(` e o `)` de um link ou de uma imagem |

- O programa escreve as marcas, como `- `, `**` ou `|`, e estas funções escrevem o que vai entre elas.
- Só há uma `\` onde algo pode mudar sem ela. `snake_case`, `2 * 3` e `C:\dir` ficam como estão. `text` não sabe
  o que vem depois nem se está em uma tabela, então `wow!` vira `wow\!` (com um link depois, seria uma imagem) e
  `a|b` vira `a\|b`.
- Elas não criam uma `String`: são para `format!`, `write!` ou `to_string`.
- Uma quebra de linha vira um espaço, que é como o Markdown a mostra, exceto em `code_block`. Para ter cada
  linha separada, também em uma tabela:

```rust
let lines: Vec<_> = message.lines().map(|line| text(line).to_string()).collect();
lines.join("<br>")
```

## Como se saem as formas comuns

Quantos textos mudam, de 2.000 de cada tipo, feitos com pedaços difíceis. É o que o
[ways.rs](../examples/ways.rs) imprime:

| | Tal como está | A lista comum de sinais | `comrak` | mdescape |
|---|--:|--:|--:|--:|
| Palavras | 2% | 0% | 0% | 0% |
| Nomes de código | 54% | 46% | 0% | 0% |
| Caminhos e endereços | 69% | 52% | 24% | 0% |
| O que começa uma lista ou um título | 82% | 31% | 10% | 0% |
| Várias linhas, em uma tabela | 69% | 51% | 37% | 0% |

| | A forma comum | mdescape |
|---|--:|--:|
| Código no meio do texto | 51% | 0% |
| Código em uma tabela | 60% | 0% |
| Um bloco de código | 8% | 0% |
| O endereço de um link | 71% | 0% |

A lista comum é ``\`*_{}[]()#+-.!|``. `comrak` é a função `escape_commonmark_inline` dele, feita para um
parágrafo de CommonMark. Aqui o texto também é lido com as tabelas e os links do GitHub, e com espaços nas
pontas. Se você já usa o [comrak](https://crates.io/crates/comrak), ele é uma boa opção para parágrafos.

## O que ele não faz

- Ele não limpa HTML nem endereços. `javascript:alert(1)` também é um endereço: verifique-o antes, se são outras
  pessoas que o escrevem.
- O GitHub transforma um endereço de e-mail em link de qualquer forma, e também muda `@name`, `#123`, `:smile:`
  e `$x$`. Uma `\` não impede isso. `code` impede.
- Ele não serve para texto entre tags HTML como `<td>`, para os dados do início de um arquivo (front matter),
  nem para o Markdown do Telegram, do Slack ou do Discord.
- Dois códigos raros são escritos com `<code>`, porque as crases não bastam ali: um com `\|` em uma tabela, e um
  com `]:` sem um `[` antes.
- Escreva com `## ` um título que possa ter um `|`, e não com uma linha de `---` embaixo, que também pode ser
  lida como uma tabela.
- O caractere U+0000 não pode estar em Markdown: os leitores o trocam por `�`.
- Ponha algo entre dois pedaços de código, ou entre uma palavra e um `**` ou um `@`. Sem isso, o Markdown
  entende outra coisa.

## Como foi verificado

- Seis leitores veem o mesmo texto, em 26 lugares de um documento: `pulldown-cmark` e `comrak`, nos testes, com
  1.000 textos aleatórios a cada vez; e o do GitHub (`cmark-gfm`), o de referência do CommonMark, `markdown-it`
  e `micromark`, com 12.000 textos, que são 1.812.000 documentos. A única diferença está em alguns poucos
  endereços impossíveis, como `//::`, que um deles escreve à sua maneira.
- Os mesmos testes falham com as formas comuns.

Ele segue o [CommonMark 0.31.2](https://spec.commonmark.org/0.31.2/) e a [especificação do
GitHub](https://github.github.com/gfm/).

## Versão mínima de Rust suportada

Rust 1.88. Ele não tem dependências, e não precisa da biblioteca padrão.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/mdescape/discussions) para perguntas.

## Licença

O [mdescape](https://github.com/fernandodilland/mdescape) é distribuído sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
