# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project overview

This repository is an mdBook-based Rust training curriculum. The root Cargo workspace contains only the `xtask` helper crate; most content is prose and examples under individual book directories.

The published site is a unified landing page plus eight mdBook outputs:

- `c-cpp-book/` — Rust for C/C++ Programmers, with both English `src/` and Chinese `src-zh/`
- `csharp-book/` — Rust for C# Programmers, with both English `src/` and Chinese `src-zh/`
- `python-book/` — Rust for Python Programmers, with both English `src/` and Chinese `src-zh/`
- `javascript-book/` — Rust for JavaScript Programmers (《写给 JavaScript 程序员的 Rust》), with both English `src/` and Chinese `src-zh/`
- `async-book/` — Async Rust, with both English `src/` and Chinese `src-zh/`
- `rust-patterns-book/` — Rust Patterns, with both English `src/` and Chinese `src-zh/`
- `type-driven-correctness-book/` — Type-Driven Correctness, with both English `src/` and Chinese `src-zh/`
- `engineering-book/` — Rust Engineering Practices, with both English `src/` and Chinese `src-zh/`

Each book has its own `book.toml`, `src/SUMMARY.md`, chapter markdown files, and Mermaid assets. The root README is bilingual English/Chinese and includes the public reading links and maintainer commands.

## Common commands

Install local documentation tooling (mdbook-epub must match the mdbook version, so pin the three together):

```bash
cargo install mdbook@0.5.3 mdbook-mermaid@0.17.0 mdbook-epub@0.5.3
```

Build and preview through the workspace xtask alias from `.cargo/config.toml`:

```bash
cargo xtask build     # build all books into site/
cargo xtask serve     # build all books, serve site/ at http://localhost:3000, rebuild a book when its sources change
cargo xtask serve --open --port 3001   # same, open the browser and listen on another port
cargo xtask deploy    # build all books into docs/ for GitHub Pages artifacts
cargo xtask pack      # package every book as EPUB + PDF into dist/ (EN + ZH)
cargo xtask pack --zh # Chinese editions only; `epub` and `pdf` select one format
cargo xtask pdf --from docs   # PDF only, printed from an existing HTML build
cargo xtask clean     # remove site/, docs/ and dist/
```

`cargo xtask` without arguments prints this list in Chinese. `scripts/preview.*`, `scripts/pack-zh.*` and `scripts/pack-all.*` are double-click wrappers around `serve --open`, `pack --zh --open` and `pack --open`; keep them in sync when renaming commands.

Build or serve one book directly:

```bash
cd async-book && mdbook build
cd async-book && mdbook serve --open
```

The English edition of each book uses `book.toml`; the Chinese edition of the translated books uses `book-zh.toml`. `cargo xtask build`/`serve` handles both automatically.

Rust checks for the xtask crate:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test --package xtask <test_name>
```

## Architecture notes

- `xtask/src/main.rs` is the site orchestrator. It defines the canonical `BOOKS` list, builds every book, writes the unified landing page, serves `site/` locally, packages EPUB and PDF files into `dist/`, and cleans generated output. `epub`, `pdf` and `pack` share one argument parser (`PackOptions`) and one list of editions.
- `cargo xtask build` writes local preview output to `site/`; `cargo xtask deploy` writes GitHub Pages output to `docs/`.
- Books listed in `ZH_BOOKS` (xtask) have a Chinese edition in `src-zh/`. They are built bilingually: the English edition normally, then a temporary `.mdbook-zh-work/` directory inside the book that holds `src-zh/`, `book-zh.toml` (copied as `book.toml`) and the shared assets, and is built under `<book>/zh/` in the destination. Add new translated books to `ZH_BOOKS`, not to the slug match in the landing page. A book that is also in `ZH_ONLY_BOOKS` is published in Chinese only: the English edition is neither built for the site nor packaged, the landing-page card has just the Chinese link and download links, and the staged Chinese copy gets an empty `language-switcher.js` instead of the toggle (the book config still lists the file).
- Links between books are written for the published site, relative to a book's pages: `[Async Rust](../async-book/)` or `../async-book/ch04-pin-and-unpin.html`. Repository paths such as `../../async-book/src/SUMMARY.md` are 404 on the site. The Chinese pages sit one directory deeper, so `retarget_zh_links` rewrites these links in the staged Chinese copy to `../../<book>/zh/…` (the other book's Chinese edition); the sources keep the English targets, which the chapter checker compares.
- `cargo xtask serve` polls the book sources every two seconds and rebuilds only the book whose files changed.
- User-facing xtask messages are Chinese. On Windows the console is switched to UTF-8 for the process lifetime (`console` module); commands report errors as `Step = Result<(), String>` instead of calling `exit`, so the original code page is always restored.
- EPUB packaging replaces Mermaid fences with PNGs rendered by the online mermaid.ink service (`MERMAID_INK_URL` overrides its base URL). The fence regex must tolerate CRLF line endings, because a Windows checkout has CRLF sources and a stricter pattern silently skips every diagram. After five diagrams fail in a row the service is treated as down and the rest stay as code blocks, so an outage never stalls a build. Before the EPUB build, `strip_heading_ids` removes `{#id}` heading attributes: mdBook's HTML output reads them as explicit ids, mdbook-epub would print them as text. Then `epub_markdown` shapes the copy for small screens (the sources and the web/PDF output are untouched): cross-book links become absolute `SITE_URL` addresses, the emoji that e-readers cannot draw are swapped for text (`replace_icons`: box titles lose 📖 💡 📌, the difficulty dots become words, ✅ / ❌ become √ / ×), every table with three or more columns becomes a list with one item per row (`stack_wide_tables`), and a `//` comment at the end of a code line over 84 columns moves to its own line above the code (`split_long_comment_lines`). The EPUBs use the complete stylesheet `EPUB_CSS` with the backend's default one switched off (`use-default-css = false`: it justifies the text, indents paragraphs, adds a margin above inline code and pads table headers), and `EPUB_INDEX_TEMPLATE` sets the right `lang`, which the backend's own template hard-codes to `en`.
- PDF packaging does not convert Markdown itself. It stages a copy of mdBook's `print.html` next to the original (so relative assets keep working), forces every `<details>` open and appends `PDF_CSS`, then prints it with a headless Chrome, Edge or Chromium found by `find_headless_browser` (`PDF_BROWSER` overrides). Chrome's `--virtual-time-budget` is unreliable in current builds, so the print relies on the page's load event alone. CI runners need `fonts-noto-cjk` and `fonts-noto-color-emoji` for the Chinese text and the difficulty emoji.
- The landing page is written Chinese-first with the English title kept as a secondary line: card titles come from `ZH_BOOKS` (translated books) and fall back to the English title, one-line descriptions from `BOOKS_DESC_ZH`, category pills from `category_label_zh`. A new book in `BOOKS` needs a line in `BOOKS_DESC_ZH`, or its card shows an empty description line. When `BOOKS_RELEASE_URL` is set, the landing page links to the packaged files of each book; otherwise cards without a Chinese edition stay single links.
- The local server in xtask is a small static file server with path decoding, null-byte rejection, traversal blocking, and canonical-path prefix checks. Preserve those checks when modifying request handling.
- Two workflows publish on pushes to `main` and `feat/toCN`. `pages.yml` installs Rust, mdBook and mdbook-mermaid, runs `cargo xtask deploy` with `BOOKS_RELEASE_URL` set, and deploys `docs/` to GitHub Pages. `books.yml` installs the pinned mdbook trio plus CJK fonts, runs `cargo xtask pack` and then `scripts/publish-books.sh`, which publishes the files as a versioned release (`v1`, `v2`, …; earlier versions stay downloadable) and marks a new version "Latest". Only `main` publishes, and a repeated run for the same commit refreshes that commit's version instead of adding one. `releases/latest/download/<slug>[-zh].epub|pdf` (the release marked Latest) are the public download links.

## Content conventions

- Keep README-visible material bilingual where the surrounding section is bilingual.
- Book content is standard mdBook markdown. Update the relevant `src/SUMMARY.md` when adding, removing, or renaming chapters.
- Mermaid support is configured per book through `mdbook-mermaid` and the local Mermaid JS/init files.
- Every book with a Chinese edition has language-switcher assets besides the Mermaid assets; the toggle works out the sibling chapter from the page URL (`<book>/zh/<chapter>` ↔ `<book>/<chapter>`), so it is not tied to a book slug. Keep English and Chinese structure aligned when changing shared navigation or chapter organization.
- The Chinese editions (`async-book/src-zh/`, `rust-patterns-book/src-zh/`, `type-driven-correctness-book/src-zh/`, `engineering-book/src-zh/`, `python-book/src-zh/`, `javascript-book/src-zh/`, `c-cpp-book/src-zh/`, `csharp-book/src-zh/`) are written for readers with no computing background: an everyday analogy first, then the exact technical statement; every term is explained on first use in a `📖 名词解释` blockquote, analogies go in `💡 生活比喻` blockquotes, and one fixed analogy table keeps the books consistent. The full rules are in `ZH-TRANSLATION-STYLE.md`.
- In the Chinese editions only prose, comments inside `rust` and C-family code blocks, and — when a chapter is translated from English — the chapter title may differ from the source. Code, diagram structure, heading levels, link targets and table shapes stay identical. After editing a Chinese chapter run `python scripts/check_zh_chapter.py <chapter.md>` (compares with the committed version), or `python scripts/check_zh_chapter.py <english.md> <chinese.md>` to compare an English chapter with its translation; it must end with `RESULT: OK`.
- Section links such as `[title](ch05-data-structures.md#tuples-and-destructuring)` keep their English anchors: a translated heading that a link points at ends with an explicit `{#english-id}` (an mdBook heading attribute), because mdBook would otherwise derive a Chinese id from the translated text. Check such links in the built pages after changing headings. `async-book` has no section links at all and the two in `rust-patterns-book` point at the Chinese ids of its own headings, so do not add English ids there.
- mdBook numbers the sidebar entries itself, so a `src-zh/SUMMARY.md` entry must not repeat its chapter number (`[为什么…](ch01-….md)`, not `[1. 为什么…]`), otherwise the sidebar shows "1. 1. …". Keep the sidebar title equal to the page's first-line title without the number and difficulty emoji.
- Besides `RESULT: OK` the checker prints two reminders that do not change the result: numbers present in the original prose but missing from the new one (check each for a lost fact) and a length ratio (Chinese characters over English characters) above 1.7. The checker accepts translated message text in `sequenceDiagram` and `stateDiagram-v2` (text after the colon, `participant … as` names) and only translated quoted labels elsewhere.
- `javascript-book` is this repository's own book, not upstream content, written for JavaScript/TypeScript developers: the English edition is in `src/`, the Chinese one for beginners in `src-zh/`. Since version 1.3 (2026-12-26) the two editions are in step: the same 35 chapters with identical file names, and every section, example, exercise, glossary box and analogy box of the Chinese chapter is in the English chapter at the same place (the Chinese edition was expanded first, in version 1.2). The code blocks are identical in both editions; only comments and user-facing strings may differ, together with the outputs promised for them, and the English edition leaves out the sentences that explain JavaScript to readers who have never used it. Change a chapter in both editions together. The English edition has its own fixed wording: British `-our` with `-ize` endings, Title Case headings, `### Common Mistakes`, `### Going Deeper: …`, `### Quick Reference`, `## Exercises`, `## Try It Yourself`, `> 📌 **See also**:`, `> **📖 Glossary`, `> **💡 Analogy`, `🔑 Solution`, links to other chapters as `[Ch. 7.1 — <chapter title>](file.md)` and `Chapter 12.1` in prose; its terms are attribute for `#[…]`, shared reference / mutable reference, fallback value, drop, code unit, Clippy for the tool and `cargo clippy` for the command, and list or vector for `Vec` (never array). Every ```rust block must compile on its own (as items, with an empty `fn main` added, or as the body of `fn main`); examples that are meant to fail are commented out and marked ❌, or tagged `rust,ignore` with the reason stated in the text. A comment that promises an output must match what the block really prints, so run the block and do not rely on `cargo check` alone (a constant overflow or an out-of-range literal index is only reported when building); examples that go online are written as functions without a `fn main`, so nobody runs them by accident. Put generic types inside backticks in headings (`### \`Rc<T>\``), because mdBook swallows a bare `<T>` as an HTML tag, and leave quotes off the labels of a `sequenceDiagram` (they are printed literally). Do not list the chapters of the introduction as headings: mdBook shows a page's headings at the top of its sidebar, which made the chapter list appear twice (bold title lines are used instead). The Chinese edition translates the comments of `js`/`ts` blocks as well and explains the JavaScript side for readers who have never used it; keep the book's term choices consistent: 调试构建 / 发布构建, `===` 严格相等, 版次 (edition), 复制 / 副本 for `clone()`, crate for Rust's packages and 包 for npm's, 属性（attribute） for `#[…]` (标注 only in 类型标注 and 生命周期标注, the type and lifetime annotations), 默认值 for a fallback value, 共享引用 / 可变引用 (not 借用 as a noun), 丢弃 for `drop` (not 丢掉), 码元 for a UTF-16 code unit, Clippy for the tool and `cargo clippy` for the command, TypeScript as “给 JavaScript 加上类型标注的一种写法”.
- Checking a chapter of `javascript-book` (the scratch scripts are rebuilt for every job; these are the rules they must follow, learned on 2026-12-24): compile and run the blocks in scratch Cargo projects with `edition = "2024"` and `[workspace]` — the book prints what `cargo new` gives and quotes the messages of that edition, so a 2021 project reports false mismatches (under 2024 `E0133` ends `requires unsafe block`, under 2021 `requires unsafe function or block`). A quoted compiler message is compared line by line with the real one, after cargo's three-space gutter is removed; it belongs to the Rust block whose lines its `N | code` excerpt reproduces, which is not always the block right before it, and a line that is commented out and carries its own `// ❌ error[E…]: …` note is checked by putting it back. A quote that points beyond the last line of its block or into another file (`tests/…`) describes the reader's whole project and cannot be checked from the block. rustc 1.100 says `borrow of moved value` when the moved value is printed and `use of moved value` when it is passed on. A server example (a `fn main` that binds a port) never ends; starting and printing its ready line is the expected result. Give every scratch package a unique name, and put `--manifest-path` before any `--` — arguments after `--` go to the test binary, and `cargo test` without a manifest runs the root workspace. To compare an English chapter of `javascript-book` with its Chinese one, check that every code block of the Chinese chapter (`rust`, `js`, `ts`) is in the English chapter in the same order and number, ignoring comments and the contents of string literals (they are translated), and that the two chapters have the same number of ```text blocks, the same mermaid structure, the same number of `##` and `###` headings and the same count of Common Mistakes, Going Deeper, exercises, solutions, glossary boxes, analogy boxes and See also lines; the English prose must contain no Chinese characters outside code.
