# mdescape

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/mdescape?style=social&logo=rust)](https://crates.io/crates/mdescape)
[![crates.io downloads](https://img.shields.io/crates/d/mdescape?style=social&logo=rust)](https://crates.io/crates/mdescape)
[![docs.rs](https://img.shields.io/docsrs/mdescape?style=social&logo=docsdotrs)](https://docs.rs/mdescape)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/mdescape/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/mdescape/actions/workflows/ci.yml)

Mete cualquier texto en Markdown sin que cambie: en un párrafo, una tabla, código, un bloque de código o un enlace.

Un programa que escribe Markdown, como un reporte, un comentario en GitHub o un registro de cambios, mete ahí nombres, rutas y
mensajes de error que no escribió él. `1986. A great year` se vuelve una lista y pierde el año, `~~~` convierte en código lo que
sigue, y un `|` rompe la tabla. Cada lugar tiene otras reglas, y una sola lista de signos no sirve para todos.

Es independiente: no es parte de GitHub, de CommonMark, de `comrak` ni de los otros lectores que se nombran aquí.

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

| Función | Dónde |
|---|---|
| `text` | Un párrafo, un título, una lista, una celda, el texto de un enlace o de una imagen |
| `code` | Código en una línea. Escribe las comillas invertidas |
| `code_in_cell` | Lo mismo, en una tabla |
| `code_block` | Líneas de código, con su lenguaje |
| `url` | Entre el `(` y el `)` de un enlace o una imagen |

- El programa escribe las marcas, como `- `, `**` o `|`, y estas funciones escriben lo que va entre ellas.
- Solo hay una `\` donde algo puede cambiar sin ella. `snake_case`, `2 * 3` y `C:\dir` quedan igual. `text` no sabe qué va
  después ni si está en una tabla, así que `wow!` es `wow\!` (con un enlace después sería una imagen) y `a|b` es `a\|b`.
- No hacen un `String`: son para `format!`, `write!` o `to_string`.
- Un salto de línea es un espacio, que es como Markdown lo muestra, menos en `code_block`. Para tener cada línea aparte, también en
  una tabla:

```rust
let lines: Vec<_> = message.lines().map(|line| text(line).to_string()).collect();
lines.join("<br>")
```

## Cómo les va a las formas usuales

Cuántos textos cambian, de 2,000 de cada tipo hechos con pedazos difíciles. Es lo que imprime [ways.rs](../examples/ways.rs):

| | Tal cual | La lista usual de signos | `comrak` | mdescape |
|---|--:|--:|--:|--:|
| Palabras | 2 % | 0 % | 0 % | 0 % |
| Nombres de código | 54 % | 46 % | 0 % | 0 % |
| Rutas y direcciones | 69 % | 52 % | 24 % | 0 % |
| Lo que empieza una lista o un título | 82 % | 31 % | 10 % | 0 % |
| Varias líneas, en una tabla | 69 % | 51 % | 37 % | 0 % |

| | La forma usual | mdescape |
|---|--:|--:|
| Código en una línea | 51 % | 0 % |
| Código en una tabla | 60 % | 0 % |
| Un bloque de código | 8 % | 0 % |
| La dirección de un enlace | 71 % | 0 % |

La lista usual es ``\`*_{}[]()#+-.!|``. `comrak` es su función `escape_commonmark_inline`, que está hecha para un párrafo de
CommonMark. Aquí el texto se lee también con las tablas y los enlaces de GitHub, y con espacios en las orillas. Si ya usas
[comrak](https://crates.io/crates/comrak), es una buena opción para párrafos.

## Qué no hace

- No limpia HTML ni direcciones. `javascript:alert(1)` también es una dirección: revísala antes, si la escriben otras personas.
- GitHub hace un enlace de un correo en cualquier caso, y también cambia `@name`, `#123`, `:smile:` y `$x$`. Una `\` no lo evita.
  `code` sí.
- No es para texto entre etiquetas de HTML como `<td>`, para los datos del inicio de un archivo, ni para el Markdown de Telegram,
  Slack o Discord.
- Dos códigos raros se escriben con `<code>`, porque ahí no bastan las comillas invertidas: uno con `\|` en una tabla, y uno con `]:`
  sin un `[` antes.
- Un título que pueda llevar `|` escríbelo con `## `, y no con una línea de `---` abajo, que también se puede leer como una tabla.
- El carácter U+0000 no puede estar en Markdown: los lectores lo cambian por `�`.
- Pon algo entre dos pedazos de código, o entre una palabra y un `**` o una `@`. Sin eso, Markdown entiende otra cosa.

## Cómo se comprobó

- Seis lectores ven el mismo texto, en 26 lugares de un documento: `pulldown-cmark` y `comrak`, en las pruebas, con 1,000 textos
  al azar cada vez; y el de GitHub (`cmark-gfm`), el de referencia de CommonMark, `markdown-it` y `micromark`, con 12,000 textos,
  que son 1,812,000 documentos. La única diferencia está en unas pocas direcciones imposibles, como `//::`, que uno de ellos
  escribe a su manera.
- Las mismas pruebas fallan con las formas usuales.

Sigue [CommonMark 0.31.2](https://spec.commonmark.org/0.31.2/) y la
[especificación de GitHub](https://github.github.com/gfm/).

## Versión mínima de Rust

Rust 1.88. No tiene dependencias ni necesita la biblioteca estándar.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/mdescape/discussions) para las preguntas.

## Licencia

[mdescape](https://github.com/fernandodilland/mdescape) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
