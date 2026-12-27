# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project overview

This repository is an mdBook-based Rust training curriculum. The root Cargo workspace contains only the `xtask` helper crate; most content is prose and examples under individual book directories.

The published site is a unified landing page plus eight mdBook outputs:

- `c-cpp-book/` — Rust for C/C++ Programmers, with both English `src/` and Chinese `src-zh/`
- `csharp-book/` — Rust for C# Programmers, with both English `src/` and Chinese `src-zh/`
- `python-book/` — Rust for Python Programmers, with both English `src/` and Chinese `src-zh/`
- `javascript-book/` — Rust for JavaScript Programmers, with both English `src/` and Chinese `src-zh/`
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
- Books listed in `ZH_BOOKS` (xtask) have a Chinese edition in `src-zh/`. They are built bilingually: the English edition normally, then a temporary `.mdbook-zh-work/` directory inside the book that holds `src-zh/`, `book-zh.toml` (copied as `book.toml`) and the shared assets, and is built under `<book>/zh/` in the destination. Add new translated books to `ZH_BOOKS`, not to the slug match in the landing page.
- Links between books are written for the published site, relative to a book's pages: `[Async Rust](../async-book/)` or `../async-book/ch04-pin-and-unpin.html`. Repository paths such as `../../async-book/src/SUMMARY.md` are 404 on the site. The Chinese pages sit one directory deeper, so `retarget_zh_links` rewrites these links in the staged Chinese copy to `../../<book>/zh/…` (the other book's Chinese edition); the sources keep the English targets, which the chapter checker compares.
- `cargo xtask serve` polls the book sources every two seconds and rebuilds only the book whose files changed.
- User-facing xtask messages are Chinese. On Windows the console is switched to UTF-8 for the process lifetime (`console` module); commands report errors as `Step = Result<(), String>` instead of calling `exit`, so the original code page is always restored.
- EPUB packaging replaces Mermaid fences with PNGs rendered by the online mermaid.ink service (`MERMAID_INK_URL` overrides its base URL). The fence regex must tolerate CRLF line endings, because a Windows checkout has CRLF sources and a stricter pattern silently skips every diagram. After five diagrams fail in a row the service is treated as down and the rest stay as code blocks, so an outage never stalls a build. Before the EPUB build, `strip_heading_ids` removes `{#id}` heading attributes: mdBook's HTML output reads them as explicit ids, mdbook-epub would print them as text.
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
- `javascript-book` is this repository's own book, not upstream content: the English original in `src/` is written for JavaScript/TypeScript developers and the Chinese edition in `src-zh/` is translated from it chapter by chapter, with identical file names and code. Every ```rust block must compile on its own (as items, with an empty `fn main` added, or as the body of `fn main`); examples that are meant to fail are commented out and marked ❌, or tagged `rust,ignore` with the reason stated in the text. A comment that promises an output must match what the block really prints, so run the block and do not rely on `cargo check` alone (a constant overflow or an out-of-range literal index is only reported when building). Put generic types inside backticks in headings (`### \`Rc<T>\``), because mdBook swallows a bare `<T>` as an HTML tag, and leave quotes off the labels of a `sequenceDiagram` (they are printed literally). The Chinese edition translates the comments of `js`/`ts` blocks as well and explains the JavaScript side for readers who have never used it; keep the book's term choices consistent: 调试构建 / 发布构建, `===` 严格相等, 版次 (edition), 复制 / 副本 for `clone()`, crate for Rust's packages and 包 for npm's, TypeScript as “给 JavaScript 加上类型标注的一种写法”.
- Since 2026-12-27 the Chinese edition of `javascript-book` also carries `进阶` sections that the English edition does not have (extra examples, common errors with the key lines of the real message, a hands-on part, exercises): written for a 14-year-old beginner, placed after the related old section, added without rewording or deleting an old line, headings prefixed `进阶：` (`进阶（选读）：` for optional depth). Every English code block must still appear in the Chinese chapter, unchanged and in order, so the English edition stays a subset of the Chinese one. The first chapter done this way is `ch02-getting-started.md`.
