use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, SystemTime};

/// Every command reports failures through this instead of calling `exit`, so the
/// console code page set by [`console::use_utf8`] is always restored.
type Step = Result<(), String>;

/// (slug, title, description, category)
const BOOKS: &[(&str, &str, &str, &str)] = &[
    (
        "c-cpp-book",
        "Rust for C/C++ Programmers",
        "Move semantics, RAII, FFI, embedded, no_std",
        "bridge",
    ),
    (
        "csharp-book",
        "Rust for C# Programmers",
        "Best for Swift / C# / Java developers",
        "bridge",
    ),
    (
        "python-book",
        "Rust for Python Programmers",
        "Dynamic → static typing, GIL-free concurrency",
        "bridge",
    ),
    (
        "javascript-book",
        "Rust for JavaScript Programmers",
        "GC'd event loop → ownership, threads, futures",
        "bridge",
    ),
    (
        "async-book",
        "Async Rust: From Futures to Production",
        "Tokio, streams, cancellation safety",
        "deep-dive",
    ),
    (
        "rust-patterns-book",
        "Rust Patterns",
        "Pin, allocators, lock-free structures, unsafe",
        "advanced",
    ),
    (
        "type-driven-correctness-book",
        "Type-Driven Correctness",
        "Type-state, phantom types, capability tokens",
        "expert",
    ),
    (
        "engineering-book",
        "Rust Engineering Practices",
        "Build scripts, cross-compilation, coverage, CI/CD",
        "practices",
    ),
];

fn project_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask must live in a workspace subdirectory")
        .to_path_buf()
}

fn main() -> ExitCode {
    let _console = console::use_utf8();

    let args: Vec<String> = env::args().skip(1).collect();
    let step = match args.first().map(|s| s.as_str()) {
        Some("build") => cmd_build(),
        Some("serve") => parse_serve_args(&args[1..]).and_then(|options| {
            cmd_build()?;
            cmd_serve(options)
        }),
        Some("deploy") => cmd_deploy(),
        Some("epub") => cmd_pack(&args[1..], &[Format::Epub]),
        Some("pdf") => cmd_pack(&args[1..], &[Format::Pdf]),
        Some("pack") => cmd_pack(&args[1..], &[Format::Epub, Format::Pdf]),
        Some("clean") => cmd_clean(),
        Some("--help" | "-h" | "help") | None => {
            print_usage(&mut std::io::stdout());
            return ExitCode::SUCCESS;
        }
        Some(other) => {
            eprintln!("未知命令：{other}\n");
            print_usage(&mut std::io::stderr());
            return ExitCode::FAILURE;
        }
    };

    match step {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("\n✗ {message}");
            ExitCode::FAILURE
        }
    }
}

fn print_usage(stream: &mut dyn Write) {
    let _ = writeln!(
        stream,
        "\
用法：cargo xtask <命令>

最常用的几条：
  serve   [--open]        启动本地预览 http://localhost:3000（改了文档会自动重新构建）
                            --open      自动打开浏览器
                            --port N    3000 端口被占用时换一个端口
  build                   把所有书构建成网页 → site/
  pack    [--zh] [--open] 打包 EPUB + PDF 电子书 → dist/
                            --zh        只打包中文版
                            --open      打包完自动打开 dist/ 文件夹
                            <书名>      只打包某一本书，例如 async-book
  epub    [同上]          只打包 EPUB → dist/
  pdf     [同上] [--from 目录]  只打包 PDF → dist/（--from：用已有的网页构建，不再重新构建）

其他命令：
  deploy                  构建到 docs/（发布到 GitHub Pages 用）
  clean                   删除 site/、docs/、dist/

不想记命令？直接双击 scripts/ 目录里的脚本：
  scripts/preview.cmd     一键预览（Windows）            scripts/preview.sh    （macOS / Linux）
  scripts/pack-zh.cmd     一键打包中文电子书（Windows）    scripts/pack-zh.sh    （macOS / Linux）
  scripts/pack-all.cmd    一键打包全部电子书（Windows）    scripts/pack-all.sh   （macOS / Linux）

第一次使用需要安装工具（只需一次）：
  cargo install mdbook mdbook-mermaid mdbook-epub
打包 PDF 还需要一个浏览器（Chrome、Edge 或 Chromium）。"
    );
}

// ── console ──────────────────────────────────────────────────────────

/// User-facing messages are Chinese, so make sure Windows consoles decode them.
mod console {
    use std::sync::atomic::{AtomicU32, Ordering};

    const CP_UTF8: u32 = 65001;

    /// Code page that was active before we switched to UTF-8 (0 = nothing to restore).
    static PREVIOUS: AtomicU32 = AtomicU32::new(0);

    /// Switch the console to UTF-8; the previous code page is restored when the
    /// returned guard is dropped, or when [`restore`] is called.
    pub fn use_utf8() -> Guard {
        if let Some(previous) = current_code_page() {
            PREVIOUS.store(previous, Ordering::SeqCst);
            set_code_page(CP_UTF8);
        }
        Guard
    }

    /// Undo [`use_utf8`]; needed before `process::exit`, which skips destructors.
    pub fn restore() {
        let previous = PREVIOUS.swap(0, Ordering::SeqCst);
        if previous != 0 {
            set_code_page(previous);
        }
    }

    pub struct Guard;

    impl Drop for Guard {
        fn drop(&mut self) {
            restore();
        }
    }

    /// `None` when there is no console or it already uses UTF-8.
    #[cfg(windows)]
    fn current_code_page() -> Option<u32> {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetConsoleOutputCP() -> u32;
        }
        // SAFETY: only reads the console's output code page; fails without a console.
        let previous = unsafe { GetConsoleOutputCP() };
        (previous != 0 && previous != CP_UTF8).then_some(previous)
    }

    #[cfg(not(windows))]
    fn current_code_page() -> Option<u32> {
        None
    }

    #[cfg(windows)]
    fn set_code_page(code_page: u32) {
        #[link(name = "kernel32")]
        extern "system" {
            fn SetConsoleOutputCP(code_page_id: u32) -> i32;
        }
        // SAFETY: only writes the console's output code page.
        unsafe { SetConsoleOutputCP(code_page) };
    }

    #[cfg(not(windows))]
    fn set_code_page(_code_page: u32) {}
}

/// Hand a URL to the default browser, or a folder path to the file manager.
fn open_in_system(target: &str) {
    let program = if cfg!(windows) {
        "cmd"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let mut command = Command::new(program);
    if cfg!(windows) {
        // `start` treats a first quoted argument as the window title, hence the empty "".
        command.args(["/C", "start", "", target]);
    } else {
        command.arg(target);
    }
    // Windows reports a non-zero exit code even when it opened the target, so the
    // status carries no information.
    let _ = command.status();
}

// ── build ────────────────────────────────────────────────────────────

fn cmd_build() -> Step {
    require_tool("mdbook", "cargo install mdbook mdbook-mermaid")?;
    build_to("site");
    Ok(())
}

fn cmd_deploy() -> Step {
    require_tool("mdbook", "cargo install mdbook mdbook-mermaid")?;
    build_to("docs");
    println!(
        "\n要发布到 GitHub Pages：提交 docs/ 目录，然后在仓库设置里选择 \"Deploy from a branch\" → /docs。"
    );
    Ok(())
}

/// Fail with an install hint when a build tool is missing from PATH.
fn require_tool(tool: &str, install: &str) -> Step {
    let found = Command::new(tool)
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if found {
        Ok(())
    } else {
        Err(format!("找不到 {tool}。请先安装（只需一次）：{install}"))
    }
}

fn build_to(dir_name: &str) {
    let root = project_root();
    let out = root.join(dir_name);

    if out.exists() {
        fs::remove_dir_all(&out).expect("failed to clean output dir");
    }
    fs::create_dir_all(&out).expect("failed to create output dir");

    println!("正在构建所有书籍 → {dir_name}/\n");

    let mut ok = 0u32;
    for &(slug, _, _, _) in BOOKS {
        if !root.join(slug).is_dir() {
            eprintln!("  ✗ 找不到 {slug}/ 目录，已跳过");
            continue;
        }
        if build_book(&root, slug, &out.join(slug)) {
            ok += 1;
        }
    }
    println!("\n  {ok}/{} 本书构建完成", BOOKS.len());

    write_landing_page(&out);

    // Prevent GitHub Pages from processing the output with Jekyll
    fs::write(out.join(".nojekyll"), "").expect("failed to create .nojekyll");
    println!("\n完成！输出在 {dir_name}/");
}

/// Build one book (English, plus Chinese when available) into `dest`.
fn build_book(root: &Path, slug: &str, dest: &Path) -> bool {
    let book_dir = root.join(slug);
    let status = match zh_book(slug) {
        Some(_) if zh_only(slug) => build_zh_only_book(slug, &book_dir, &dest.join("zh")),
        Some(_) => build_bilingual_book(slug, &book_dir, dest),
        None => mdbook_build(&book_dir, dest),
    };

    if status {
        let edition = if zh_only(slug) {
            "（仅中文）"
        } else if zh_book(slug).is_some() {
            "（英文 + 中文）"
        } else {
            ""
        };
        println!("  ✓ {slug}{edition}");
    } else {
        eprintln!("  ✗ {slug} 构建失败");
    }
    status
}

fn mdbook_build(book_dir: impl AsRef<Path>, dest: &Path) -> bool {
    Command::new("mdbook")
        .args(["build", "--dest-dir"])
        .arg(dest)
        .current_dir(book_dir)
        .status()
        .expect("failed to run mdbook — is it installed?")
        .success()
}

/// Build the English edition, then the Chinese edition of a translated book.
/// mdbook only ever reads `book.toml`, so the Chinese sources are staged in a
/// temporary work directory with `book-zh.toml` copied over as `book.toml`.
fn build_bilingual_book(slug: &str, book_dir: &Path, dest: &Path) -> bool {
    if !mdbook_build(book_dir, dest) {
        return false;
    }

    let zh_work = book_dir.join(".mdbook-zh-work");
    stage_zh_edition(book_dir, &zh_work, true);
    let zh_ok = mdbook_build(&zh_work, &dest.join("zh"));

    let _ = fs::remove_dir_all(&zh_work);
    if !zh_ok {
        eprintln!("  ✗ {slug} 中文版构建失败");
    }
    zh_ok
}

/// Build only the Chinese edition of a book in `ZH_ONLY_BOOKS`, into `<book>/zh/`
/// like every other Chinese edition (the landing page links there).
fn build_zh_only_book(slug: &str, book_dir: &Path, dest: &Path) -> bool {
    let zh_work = book_dir.join(".mdbook-zh-work");
    stage_zh_edition(book_dir, &zh_work, false);
    let ok = mdbook_build(&zh_work, dest);

    let _ = fs::remove_dir_all(&zh_work);
    if !ok {
        eprintln!("  ✗ {slug} 中文版构建失败");
    }
    ok
}

/// Copy the Chinese sources and assets of a book into a work directory as an
/// mdBook project (`book-zh.toml` becomes `book.toml`). The language switcher
/// is left out when the book has no published English edition to switch to.
fn stage_zh_edition(book_dir: &Path, zh_work: &Path, with_switcher: bool) {
    if zh_work.exists() {
        fs::remove_dir_all(zh_work).expect("failed to clean zh work dir");
    }
    fs::create_dir_all(zh_work).expect("failed to create zh work dir");

    copy_dir_all(&book_dir.join("src-zh"), &zh_work.join("src-zh")).expect("failed to copy zh source");
    retarget_zh_links(&zh_work.join("src-zh"));

    for file in ZH_ASSETS {
        if *file == "language-switcher.js" && !with_switcher {
            // the config still lists the file, so it has to exist
            fs::write(
                zh_work.join(file),
                "// This book is published in Chinese only for now: there is no language switch.\n",
            )
            .expect("failed to write switcher stub");
            continue;
        }
        fs::copy(book_dir.join(file), zh_work.join(file)).expect("failed to copy zh asset");
    }
    fs::copy(book_dir.join("book-zh.toml"), zh_work.join("book.toml")).expect("failed to copy zh config");
}

/// The Chinese edition is built one directory deeper than the English one
/// (`<book>/zh/`), so a link that leaves the book — the companion link
/// `[Async Rust](../async-book/)` — needs one more `../`. It also points at the
/// Chinese edition of the other book when there is one, so a Chinese reader is
/// not sent to an English page. The sources keep the English link targets.
fn retarget_zh_links(dir: &Path) {
    for entry in fs::read_dir(dir).expect("failed to read zh source") {
        let path = entry.expect("failed to read zh source").path();
        if path.is_dir() {
            retarget_zh_links(&path);
        } else if path.extension().is_some_and(|ext| ext == "md") {
            let markdown = fs::read_to_string(&path).expect("failed to read zh chapter");
            let rewritten = retarget_links(&markdown);
            if rewritten != markdown {
                fs::write(&path, rewritten).expect("failed to write zh chapter");
            }
        }
    }
}

/// `../other-book/…` becomes `../../other-book/zh/…` (without `zh/` when the
/// other book has no Chinese edition); links inside code fences are left alone.
fn retarget_links(markdown: &str) -> String {
    let mut out = String::with_capacity(markdown.len());
    let mut fenced = false;
    for line in markdown.split_inclusive('\n') {
        let indent = line.trim_start();
        if indent.starts_with("```") || indent.starts_with("~~~") {
            fenced = !fenced;
            out.push_str(line);
        } else if fenced {
            out.push_str(line);
        } else {
            out.push_str(&retarget_line(line));
        }
    }
    out
}

/// Rewrite every `](../book/…)` of one line.
fn retarget_line(line: &str) -> String {
    const LEAVES_BOOK: &str = "](../";
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(start) = rest.find(LEAVES_BOOK) {
        let after = &rest[start + LEAVES_BOOK.len()..];
        let end = after.find([')', ' ', '\t', '"']).unwrap_or(after.len());
        let (target, following) = after.split_at(end);
        let (slug, path) = target.split_once('/').unwrap_or((target, ""));
        out.push_str(&rest[..start + LEAVES_BOOK.len()]);
        if BOOKS.iter().any(|&(other, ..)| other == slug) {
            out.push_str("../");
            out.push_str(slug);
            out.push('/');
            if zh_book(slug).is_some() {
                out.push_str("zh/");
            }
            out.push_str(path);
        } else {
            out.push_str(target);
        }
        rest = following;
    }
    out.push_str(rest);
    out
}

/// Poll the book sources and rebuild whichever book changed, so `serve` shows
/// edits without being restarted.
fn watch_sources(root: PathBuf) {
    thread::spawn(move || {
        let mut previous = source_snapshot(&root);
        loop {
            thread::sleep(Duration::from_secs(2));

            let current = source_snapshot(&root);
            let changed: Vec<&str> = BOOKS
                .iter()
                .enumerate()
                .filter(|(i, _)| current[*i] != previous[*i])
                .map(|(_, (slug, ..))| *slug)
                .collect();
            previous = current;

            for slug in changed {
                println!("\n检测到 {slug} 有改动，正在重新构建 …");
                // A panic must not take the watcher down silently.
                let ok = catch_unwind(AssertUnwindSafe(|| {
                    build_book(&root, slug, &root.join("site").join(slug))
                }))
                .unwrap_or(false);
                if ok {
                    println!("  重新构建完成，刷新浏览器即可看到");
                } else {
                    eprintln!("  ✗ 构建失败：修好文档并保存后会自动重试");
                }
            }
        }
    });
}

/// Modification time of every watched file of each book, in `BOOKS` order.
fn source_snapshot(root: &Path) -> Vec<BTreeMap<PathBuf, Option<SystemTime>>> {
    BOOKS
        .iter()
        .map(|&(slug, ..)| {
            let book_dir = root.join(slug);
            let mut files = BTreeMap::new();
            let mut record = |path: PathBuf| {
                let mtime = fs::metadata(&path).and_then(|m| m.modified()).ok();
                files.insert(path, mtime);
            };

            for dir in ["src", "src-zh"] {
                collect_files(&book_dir.join(dir), &mut record);
            }
            // Config and assets referenced from book.toml live in the book root.
            if let Ok(entries) = fs::read_dir(&book_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    let ext = path.extension().and_then(|e| e.to_str());
                    if matches!(ext, Some("toml" | "css" | "js")) {
                        record(path);
                    }
                }
            }
            files
        })
        .collect()
}

fn collect_files(dir: &Path, record: &mut impl FnMut(PathBuf)) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files(&path, record);
        } else {
            record(path);
        }
    }
}

fn copy_dir_all(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let target = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_all(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn category_label(cat: &str) -> &str {
    match cat {
        "bridge" => "Bridge",
        "deep-dive" => "Deep Dive",
        "advanced" => "Advanced",
        "expert" => "Expert",
        "practices" => "Practices",
        _ => cat,
    }
}

fn category_label_zh(cat: &str) -> &str {
    match cat {
        "bridge" => "桥接",
        "deep-dive" => "深入探索",
        "advanced" => "高级",
        "expert" => "专家",
        "practices" => "工程实践",
        _ => cat,
    }
}

/// One-line Chinese description of every book in `BOOKS`, keyed by slug.
const BOOKS_DESC_ZH: &[(&str, &str)] = &[
    ("c-cpp-book", "移动语义、RAII、FFI、嵌入式、no_std"),
    ("csharp-book", "最适合 Swift、C#、Java 开发者"),
    ("python-book", "从动态类型到静态类型，不受 GIL 限制的并发"),
    (
        "javascript-book",
        "垃圾回收、单线程事件循环 → 所有权、线程、Future",
    ),
    ("async-book", "Tokio、流、取消安全"),
    ("rust-patterns-book", "Pin、分配器、无锁结构、unsafe"),
    (
        "type-driven-correctness-book",
        "类型状态、幻影类型、能力令牌",
    ),
    ("engineering-book", "构建脚本、交叉编译、代码覆盖率、CI/CD"),
];

fn book_desc_zh(slug: &str) -> &'static str {
    BOOKS_DESC_ZH
        .iter()
        .find(|&&(s, _)| s == slug)
        .map(|&(_, desc)| desc)
        .unwrap_or("")
}

/// Links to a book's packaged files, when `BOOKS_RELEASE_URL` says where they
/// are published (the release workflow sets it for the deployed site).
fn download_links(slug: &str, release: Option<&str>) -> String {
    let Some(base) = release else {
        return String::new();
    };
    if zh_only(slug) {
        // no English edition is packaged for this book
        return format!(
            r#"<p class="downloads"><span class="nb">下载 / Download：中文版</span> <a href="{base}/{slug}-zh.epub">EPUB</a> · <a href="{base}/{slug}-zh.pdf">PDF</a></p>"#
        );
    }
    // The labels are kept on one line so a narrow card never breaks "中文版" apart.
    let mut links = format!(
        r#"<p class="downloads"><span class="nb">下载 / Download：英文版</span> <a href="{base}/{slug}.epub">EPUB</a> · <a href="{base}/{slug}.pdf">PDF</a>"#
    );
    if zh_book(slug).is_some() {
        links.push_str(&format!(
            r#" <span class="nb">｜ 中文版</span> <a href="{base}/{slug}-zh.epub">EPUB</a> · <a href="{base}/{slug}-zh.pdf">PDF</a>"#
        ));
    }
    links.push_str("</p>");
    links
}

fn write_landing_page(site: &Path) {
    let release = env::var("BOOKS_RELEASE_URL").ok();
    let cards: String = BOOKS
        .iter()
        .map(|&(slug, title, desc, cat)| {
            let label = format!("{} · {}", category_label_zh(cat), category_label(cat));
            let downloads = download_links(slug, release.as_deref());
            let zh_title = zh_book(slug)
                .map(|book| book.title)
                .unwrap_or(title);
            let header = format!(
                r#"<h2>{zh_title} <span class="label">{label}</span></h2>
      <p class="en-title">{title} &mdash; {desc}</p>
      <p>{}</p>"#,
                book_desc_zh(slug)
            );
            if zh_only(slug) {
                // published in Chinese only: one reading link, no "Read in English"
                format!(
                    r#"    <div class="card cat-{cat}">
      {header}
      <p class="links"><a href="{slug}/zh/">阅读中文版</a><span class="note">英文版暂未发布</span></p>
      {downloads}
    </div>"#
                )
            } else if zh_book(slug).is_some() {
                format!(
                    r#"    <div class="card cat-{cat}">
      {header}
      <p class="links"><a href="{slug}/zh/">阅读中文版</a><a href="{slug}/">Read in English</a></p>
      {downloads}
    </div>"#
                )
            } else if downloads.is_empty() {
                // Without packaged files the whole card stays a single link.
                format!(
                    r#"    <a class="card cat-{cat}" href="{slug}/">
      {header}
      <p class="links"><span class="go">在线阅读（英文）</span><span class="note">中文版暂无</span></p>
    </a>"#
                )
            } else {
                format!(
                    r#"    <div class="card cat-{cat}">
      {header}
      <p class="links"><a href="{slug}/">在线阅读（英文）</a><span class="note">中文版暂无</span></p>
      {downloads}
    </div>"#
                )
            }
        })
        .collect::<Vec<_>>()
        .join("\n");

    let html = format!(
        r##"<!DOCTYPE html>
<html lang="zh-CN">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Rust 培训书籍 · Rust Training Books</title>
  <style>
    :root {{
      --bg: #1a1a2e;
      --card-bg: #16213e;
      --accent: #e94560;
      --text: #eee;
      --muted: #a8a8b3;
      --clr-bridge: #4ade80;
      --clr-deep-dive: #22d3ee;
      --clr-advanced: #fbbf24;
      --clr-expert: #c084fc;
      --clr-practices: #2dd4bf;
    }}
    * {{ margin: 0; padding: 0; box-sizing: border-box; }}
    body {{
      font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, 'PingFang SC',
        'Microsoft YaHei', 'Noto Sans CJK SC', 'Hiragino Sans GB', sans-serif;
      background: var(--bg);
      color: var(--text);
      min-height: 100vh;
      display: flex;
      flex-direction: column;
      align-items: center;
      padding: 3rem 1rem;
    }}
    h1 {{ font-size: 2.5rem; margin-bottom: 0.5rem; }}
    h1 span {{ color: var(--accent); }}
    h1 .en {{ color: var(--muted); font-size: 0.5em; font-weight: 500; margin-left: 0.7rem; white-space: nowrap; }}
    .subtitle {{ color: var(--muted); font-size: 1.1rem; margin-bottom: 1.2rem; }}

    /* Legend */
    .legend {{
      display: flex; flex-wrap: wrap; gap: 0.6rem 1.4rem;
      justify-content: center; margin-bottom: 2.2rem;
      font-size: 0.8rem; color: var(--muted);
    }}
    .legend-item {{ display: flex; align-items: center; gap: 0.35rem; }}
    .legend-dot {{
      width: 10px; height: 10px; border-radius: 50%; flex-shrink: 0;
    }}

    /* Grid & Cards */
    .grid {{
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
      gap: 1.5rem;
      max-width: 1000px;
      width: 100%;
    }}
    .card {{
      background: var(--card-bg);
      border-radius: 12px;
      padding: 1.5rem 1.5rem 1.5rem 1.25rem;
      text-decoration: none;
      color: var(--text);
      transition: transform 0.15s, box-shadow 0.15s;
      border: 1px solid rgba(255,255,255,0.05);
      border-left: 4px solid var(--stripe);
    }}
    .card:hover {{
      transform: translateY(-4px);
      box-shadow: 0 8px 25px color-mix(in srgb, var(--stripe) 30%, transparent);
      border-color: rgba(255,255,255,0.08);
      border-left-color: var(--stripe);
    }}
    .card h2 {{ font-size: 1.2rem; margin-bottom: 0.5rem; display: flex; align-items: center; gap: 0.6rem; flex-wrap: wrap; }}
    .card p  {{ color: var(--muted); font-size: 0.9rem; line-height: 1.4; }}
    .card .en-title {{ font-size: 0.78rem; margin-bottom: 0.3rem; color: color-mix(in srgb, var(--muted) 75%, transparent); }}
    .card .links {{ display: flex; gap: 0.75rem; margin-top: 0.9rem; align-items: baseline; flex-wrap: wrap; }}
    .card .links a, .card .links .go {{ color: var(--accent); font-weight: 600; text-decoration: none; }}
    .card .links a:hover {{ text-decoration: underline; }}
    .card .links .note {{ color: var(--muted); font-size: 0.8rem; }}
    .card .downloads {{ color: var(--muted); font-size: 0.85rem; margin-top: 0.6rem; }}
    .card .downloads .nb {{ white-space: nowrap; }}
    .card .downloads a {{ color: var(--accent); text-decoration: none; }}
    .card .downloads a:hover {{ text-decoration: underline; }}

    /* Category colours */
    .cat-bridge     {{ --stripe: var(--clr-bridge); }}
    .cat-deep-dive  {{ --stripe: var(--clr-deep-dive); }}
    .cat-advanced   {{ --stripe: var(--clr-advanced); }}
    .cat-expert     {{ --stripe: var(--clr-expert); }}
    .cat-practices  {{ --stripe: var(--clr-practices); }}

    /* Label pill */
    .label {{
      font-size: 0.68rem; font-weight: 700; letter-spacing: 0.03em;
      text-transform: uppercase; padding: 0.15em 0.55em;
      border-radius: 4px; white-space: nowrap; flex-shrink: 0;
      color: var(--bg); background: var(--stripe);
    }}

    footer {{ margin-top: 3rem; color: var(--muted); font-size: 0.85rem; }}
  </style>
</head>
<body>
  <h1>🦀 <span>Rust</span> 培训书籍 <span class="en">Rust Training Books</span></h1>
  <p class="subtitle">选一本符合你背景的书 · Pick the guide that matches your background</p>

  <div class="legend">
    <span class="legend-item"><span class="legend-dot" style="background:var(--clr-bridge)"></span> 桥接 Bridge：从另一门语言转来学 Rust</span>
    <span class="legend-item"><span class="legend-dot" style="background:var(--clr-deep-dive)"></span> 深入探索 Deep Dive</span>
    <span class="legend-item"><span class="legend-dot" style="background:var(--clr-advanced)"></span> 高级 Advanced</span>
    <span class="legend-item"><span class="legend-dot" style="background:var(--clr-expert)"></span> 专家 Expert</span>
    <span class="legend-item"><span class="legend-dot" style="background:var(--clr-practices)"></span> 工程实践 Practices</span>
  </div>

  <div class="grid">
{cards}
  </div>
  <footer>用 <a href="https://rust-lang.github.io/mdBook/" style="color:var(--accent)">mdBook</a> 构建 · Built with mdBook</footer>
</body>
</html>
"##
    );

    let path = site.join("index.html");
    fs::write(&path, html).expect("failed to write index.html");
    println!("  ✓ index.html");
}

enum ResolveResult {
    File(PathBuf),
    Redirect(String),
    NotFound,
}

/// Resolve `request_target` (HTTP request path, e.g. `/foo/bar?x=1`) to a file under `site_canon`.
/// Returns `ResolveResult::File` for success, `Redirect` if a trailing slash is needed for a directory,
/// or `NotFound` for traversal attempts or missing files.
///
/// NOTE: This function preserves and hardens the multi-layer security from PR#18:
/// 1. Percent-decoding via `percent_decode_path`.
/// 2. Null byte rejection.
/// 3. Traversal blocking (`..`).
/// 4. Symlink escape prevention via canonicalization and prefix checking.
fn resolve_site_file(site_canon: &Path, request_target: &str) -> ResolveResult {
    let path_only = match request_target
        .split('?')
        .next()
        .and_then(|s| s.split('#').next())
    {
        Some(p) => p,
        None => return ResolveResult::NotFound,
    };

    // [Security] Handle percent-encoding and reject null bytes (from PR#18)
    let decoded = percent_decode_path(path_only);
    if decoded.as_bytes().contains(&0) {
        return ResolveResult::NotFound;
    }

    let rel = decoded.trim_start_matches('/');
    let mut file_path = site_canon.to_path_buf();
    if !rel.is_empty() {
        for seg in rel.split('/').filter(|s| !s.is_empty()) {
            // [Security] Block directory traversal (from PR#18)
            if seg == ".." {
                return ResolveResult::NotFound;
            }
            file_path.push(seg);
        }
    }

    if file_path.is_dir() {
        // If it refers to a directory but lacks a trailing slash, redirect so relative links work.
        if !request_target.ends_with('/') && !request_target.is_empty() {
            return ResolveResult::Redirect(format!("{path_only}/"));
        }
        file_path.push("index.html");
    }

    // [Security] Canonicalize and verify we're still within site_canon (from PR#18)
    let real = match fs::canonicalize(&file_path) {
        Ok(r) => r,
        Err(_) => return ResolveResult::NotFound,
    };

    if !real.starts_with(site_canon) || !real.is_file() {
        return ResolveResult::NotFound;
    }

    ResolveResult::File(real)
}

fn hex_val(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

fn percent_decode_path(input: &str) -> String {
    let mut decoded = Vec::with_capacity(input.len());
    let b = input.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let (Some(hi), Some(lo)) = (hex_val(b[i + 1]), hex_val(b[i + 2])) {
                decoded.push(hi << 4 | lo);
                i += 3;
                continue;
            }
        }
        decoded.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

// ── serve ────────────────────────────────────────────────────────────

/// Options of the `serve` command: open the browser, and the port to listen on.
struct ServeOptions {
    open: bool,
    port: u16,
}

/// Validate `serve` arguments before anything is built.
fn parse_serve_args(args: &[String]) -> Result<ServeOptions, String> {
    let mut options = ServeOptions {
        open: false,
        port: 3000,
    };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--open" => options.open = true,
            "--port" => {
                options.port = args
                    .next()
                    .and_then(|value| value.parse().ok())
                    .ok_or("--port 后面要跟一个端口号，例如：cargo xtask serve --port 3001")?;
            }
            other => return Err(format!("不认识的参数：{other}")),
        }
    }
    Ok(options)
}

fn cmd_serve(options: ServeOptions) -> Step {
    let ServeOptions { open, port } = options;

    let site = project_root().join("site");
    let site_canon = fs::canonicalize(&site)
        .map_err(|_| "找不到 site/ 目录，请先运行：cargo xtask build".to_string())?;
    let listener = TcpListener::bind(("127.0.0.1", port)).map_err(|_| {
        format!(
            "端口 {port} 被占用了。也许已经开着一个预览窗口，直接在浏览器访问 http://localhost:{port}/ 即可；\
             或者换一个端口：cargo xtask serve --port {}",
            port.saturating_add(1)
        )
    })?;

    // Handle Ctrl+C gracefully so cargo doesn't report an error
    ctrlc_exit();

    let base = format!("http://localhost:{port}");
    println!("\n预览已启动：{base}/");
    for book in ZH_BOOKS {
        println!("  {}（中文版）：{base}/{}/zh/", book.title, book.slug);
    }
    println!("改动任意文档后会自动重新构建，刷新浏览器即可看到。按 Ctrl+C 或关闭窗口即可停止。");

    if open {
        open_in_system(&format!("{base}/"));
    }
    watch_sources(project_root());

    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let site_canon = site_canon.clone();
        thread::spawn(move || handle_connection(stream, &site_canon));
    }

    Ok(())
}

/// Answer a single HTTP request on `stream`, then close the connection.
fn handle_connection(mut stream: TcpStream, site_canon: &Path) {
    // Browsers keep spare connections open without ever sending a request.
    // Waiting on one of those must not block the other connections, so every
    // connection is served on its own thread and gives up reading after a while.
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let mut buf = [0u8; 4096];
    let n = stream.read(&mut buf).unwrap_or(0);
    if n == 0 {
        return;
    }
    let request = String::from_utf8_lossy(&buf[..n]);

    let path = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");

    match resolve_site_file(site_canon, path) {
        ResolveResult::File(file_path) => {
            let body = fs::read(&file_path).unwrap_or_default();
            let mime = guess_mime(&file_path);
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(&body);
        }
        ResolveResult::Redirect(new_path) => {
            let header = format!(
                "HTTP/1.1 301 Moved Permanently\r\nLocation: {new_path}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            );
            let _ = stream.write_all(header.as_bytes());
        }
        ResolveResult::NotFound => {
            let body = b"404 Not Found";
            let header = format!(
                "HTTP/1.1 404 Not Found\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(body);
        }
    }
}

/// Install a Ctrl+C handler that exits cleanly (code 0) instead of
/// letting the OS terminate with STATUS_CONTROL_C_EXIT.
fn ctrlc_exit() {
    ctrlc::set_handler(move || {
        console::restore();
        std::process::exit(0);
    })
    .expect("Error setting Ctrl-C handler");
}

fn guess_mime(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css",
        Some("js") => "application/javascript",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        Some("json") => "application/json",
        _ => "application/octet-stream",
    }
}

// ── epub ────────────────────────────────────────────────────────────

/// The complete stylesheet of the EPUBs. The backend's default stylesheet is
/// switched off (`use-default-css = false`): it justifies the text, indents
/// every paragraph, puts a 1 em margin above each inline code span and pads
/// table header cells by 20 px, none of which suits a small e-reader screen.
/// No background, text or link colour is set: the reading system's theme decides
/// them, so night mode stays readable.
const EPUB_CSS: &str = r#"html { font-size: 100%; }
body {
  margin: 0 0.4em;
  padding: 0;
  font-family: "Noto Serif CJK SC", "Source Han Serif SC", "Songti SC", "SimSun", serif;
  line-height: 1.7;
  text-align: left;
}
h1, h2, h3, h4 {
  font-family: "Noto Sans CJK SC", "Source Han Sans SC", "PingFang SC", "Microsoft YaHei", sans-serif;
  font-weight: bold;
  line-height: 1.35;
  text-align: left;
  margin: 1.4em 0 0.6em;
  page-break-after: avoid;
}
h1 { font-size: 1.7em; margin-top: 0.6em; }
h2 {
  font-size: 1.45em;
  margin-top: 0.4em;
  border-bottom: 1px solid #999;
  padding-bottom: 0.25em;
}
h3 { font-size: 1.2em; }
h4 { font-size: 1.05em; }
p { margin: 0 0.5em; text-indent: 0; orphans: 2; widows: 2; }
ul, ol { margin: 0.4em 0 0.8em; padding-left: 1.4em; }
li { margin: 0 0 0.25em; }
a { color: inherit; text-decoration: underline; }
strong, b { font-weight: bold; }
em, i { font-style: italic; }
blockquote {
  margin: 0.8em 0;
  padding: 0.3em 0.2em 0.3em 0.8em;
  border-left: 3px solid #7f8c8d;
}
blockquote p { margin: 0.3em 0; }
blockquote ul, blockquote ol { margin: 0.2em 0 0.3em; }
hr { border: 0; border-top: 1px solid #bbb; height: 0; margin: 1.4em 0; }
code {
  font-family: "Noto Sans Mono CJK SC", Consolas, "Courier New", monospace;
  font-size: 0.86em;
  margin: 0;
  padding: 0;
  color: inherit;
  white-space: normal;          /* inline code may wrap, also inside table cells */
  overflow-wrap: break-word;
  word-wrap: break-word;
}
pre {
  margin: 0.8em 0;
  padding: 0.5em 0.6em;
  border-left: 3px solid #7f8c8d;
  font-family: "Noto Sans Mono CJK SC", Consolas, "Courier New", monospace;
  font-size: 0.75em;            /* named here too: a bare `monospace` makes WebKit and Blink shrink em sizes */
  line-height: 1.4;
  white-space: pre-wrap;        /* long lines wrap instead of running off the page */
  word-wrap: break-word;
  overflow-wrap: break-word;
  word-break: normal;
}
pre code {
  display: block;
  font-size: 1em;
  line-height: 1.4;
  margin: 0;
  padding: 0;
  white-space: inherit;
}
table {
  width: 100%;
  border-collapse: collapse;
  margin: 0.8em 0;
  font-size: 0.85em;
}
th, td {
  border: 1px solid #999;
  padding: 0.25em 0.35em;
  vertical-align: top;
  text-align: left;
  white-space: normal;
  overflow-wrap: break-word;
}
th { font-weight: bold; }
img { max-width: 100%; max-height: 95vh; height: auto; }
details { margin: 0.8em 0; padding: 0.3em 0.6em; border: 1px solid #999; }
summary { font-weight: bold; margin: 0.2em 0; }
sup, sub { font-size: 0.75em; line-height: 0; }
"#;

/// Chapter template of the EPUBs. The backend's own template hard-codes
/// `lang="en"`, so the language is filled in here for each edition.
const EPUB_INDEX_TEMPLATE: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="no"?>
<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.1//EN" "http://www.w3.org/TR/xhtml11.dtd">
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" xml:lang="{lang}" lang="{lang}">
<head>
    <meta http-equiv="Content-Type" content="text/html; charset=utf-8" />
    <title>{{ title }}</title>
    <link rel="stylesheet" href="{{ stylesheet }}" />
</head>
<body>
    {{{ body }}}
</body>
</html>
"#;

/// Public address of the site; links from one book to another inside an EPUB
/// point here, since the sibling book is not part of the e-book file.
const SITE_URL: &str = "https://hearsay316.github.io/RustTraining";

/// Books that have a Chinese edition in `src-zh/`.
struct ZhBook {
    slug: &'static str,
    /// Title of the Chinese edition (also used as the EPUB title).
    title: &'static str,
}

/// Files besides `book-zh.toml` that every Chinese edition shares with the English one.
const ZH_ASSETS: &[&str] = &[
    "mermaid.min.js",
    "mermaid-init.js",
    "language-switcher.css",
    "language-switcher.js",
];

const ZH_BOOKS: &[ZhBook] = &[
    ZhBook {
        slug: "async-book",
        title: "Async Rust：从 Future 到生产实践",
    },
    ZhBook {
        slug: "rust-patterns-book",
        title: "Rust 模式与工程实践",
    },
    ZhBook {
        slug: "engineering-book",
        title: "Rust 工程实践：不止 cargo build",
    },
    ZhBook {
        slug: "type-driven-correctness-book",
        title: "Rust 类型驱动的正确性",
    },
    ZhBook {
        slug: "python-book",
        title: "写给 Python 程序员的 Rust",
    },
    ZhBook {
        slug: "c-cpp-book",
        title: "写给 C/C++ 程序员的 Rust",
    },
    ZhBook {
        slug: "csharp-book",
        title: "写给 C# 程序员的 Rust",
    },
    ZhBook {
        slug: "javascript-book",
        title: "写给 JavaScript 程序员的 Rust",
    },
];

fn zh_book(slug: &str) -> Option<&'static ZhBook> {
    ZH_BOOKS.iter().find(|book| book.slug == slug)
}

/// Books that are published in Chinese only for now: their Chinese edition has
/// moved ahead of the English one, so the English edition is neither built for
/// the site nor packaged until it is brought back in step. The sources stay.
const ZH_ONLY_BOOKS: &[&str] = &["javascript-book"];

fn zh_only(slug: &str) -> bool {
    ZH_ONLY_BOOKS.contains(&slug)
}

/// Every packaged format (EPUB, PDF) is written to this directory.
const DIST_DIR: &str = "dist";

#[derive(Clone, Copy)]
enum Format {
    Epub,
    Pdf,
}

/// One file to produce: which book, the title to show, and whether it is the Chinese edition.
struct Edition {
    slug: &'static str,
    title: &'static str,
    zh: bool,
}

impl Edition {
    /// `async-book`, `async-book-zh`, ...
    fn file_stem(&self) -> String {
        if self.zh {
            format!("{}-zh", self.slug)
        } else {
            self.slug.to_string()
        }
    }

    fn label(&self) -> String {
        let edition = if self.zh { "中文版" } else { "英文版" };
        format!("{}（{edition}）", self.title)
    }
}

/// Arguments shared by `epub`, `pdf` and `pack`.
struct PackOptions<'a> {
    only_zh: bool,
    open: bool,
    single_slug: Option<&'a str>,
    /// An existing HTML build to print from, instead of building the site again.
    html_dir: Option<String>,
}

impl<'a> PackOptions<'a> {
    fn parse(args: &'a [String]) -> Result<Self, String> {
        let mut options = PackOptions {
            only_zh: false,
            open: false,
            single_slug: None,
            html_dir: None,
        };
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--zh" => options.only_zh = true,
                "--open" => options.open = true,
                "--from" => {
                    let dir = args
                        .next()
                        .ok_or("--from 后面要跟一个目录，例如：cargo xtask pdf --from docs")?;
                    options.html_dir = Some(dir.clone());
                }
                other if other.starts_with("--") => return Err(format!("不认识的参数：{other}")),
                other => {
                    if !BOOKS.iter().any(|(s, ..)| *s == other) {
                        let known: Vec<&str> = BOOKS.iter().map(|(s, ..)| *s).collect();
                        return Err(format!("没有叫 {other} 的书。可选：{}", known.join("、")));
                    }
                    options.single_slug = Some(other);
                }
            }
        }
        Ok(options)
    }
}

/// Package the selected editions in the given formats.
fn cmd_pack(args: &[String], formats: &[Format]) -> Step {
    let options = PackOptions::parse(args)?;
    require_tool("mdbook", "cargo install mdbook mdbook-mermaid")?;
    if formats.iter().any(|f| matches!(f, Format::Epub)) {
        require_tool("mdbook-epub", "cargo install mdbook-epub")?;
    }
    let root = project_root();
    let dist = root.join(DIST_DIR);

    let mut editions = Vec::new();
    for &(slug, title, _, _) in BOOKS {
        if options.single_slug.is_some_and(|s| s != slug) {
            continue;
        }
        if !root.join(slug).is_dir() {
            eprintln!("  ✗ 找不到 {slug}/ 目录，已跳过");
            continue;
        }
        if !options.only_zh && !zh_only(slug) {
            editions.push(Edition {
                slug,
                title,
                zh: false,
            });
        }
        if let Some(zh) = zh_book(slug) {
            editions.push(Edition {
                slug,
                title: zh.title,
                zh: true,
            });
        }
    }

    fs::create_dir_all(&dist).map_err(|e| format!("无法创建 {DIST_DIR}/ 目录：{e}"))?;

    let mut failures = 0u32;
    for format in formats {
        match format {
            Format::Epub => {
                println!("\n正在打包 EPUB → {DIST_DIR}/");
                println!("（流程图需要联网渲染成图片，每本大约需要一分钟）\n");
                for edition in &editions {
                    match build_single_epub(
                        &root.join(edition.slug),
                        edition.slug,
                        edition.title,
                        edition.zh,
                        &dist,
                    ) {
                        Ok(f) => println!("  ✓ {}\n      {}", edition.label(), f.display()),
                        Err(e) => {
                            eprintln!("  ✗ {} 打包失败：{e}", edition.label());
                            failures += 1;
                        }
                    }
                }
            }
            Format::Pdf => failures += build_pdfs(&options, &editions, &dist),
        }
    }

    if failures > 0 {
        return Err(format!("{failures} 个文件打包失败（详见上方日志）"));
    }
    println!("\n完成！电子书在：{}", dist.display());
    if options.open {
        open_in_system(&dist.display().to_string());
    }
    Ok(())
}

// ── pdf ──────────────────────────────────────────────────────────────

/// Styles for the printed book, appended to mdBook's own print stylesheet.
const PDF_CSS: &str = r#"
@page { size: A4; margin: 14mm 12mm 16mm; }
main { font-size: 15px; line-height: 1.6; }
main blockquote, main .mermaid, main tr, main li { break-inside: avoid; }
main pre, main pre > code { break-inside: auto; orphans: 4; widows: 4; }
main pre > code { white-space: pre-wrap; word-break: break-word; }
/* mdBook scrolls wide tables and pads every cell by 20px; on paper neither
   fits, so tighten the cells and never print a scrollbar. */
main .table-wrapper { overflow: visible; }
main table { font-size: 0.84em; }
main table th, main table td { padding: 3px 8px; }
main table th, main table td:first-child { white-space: nowrap; }
main details { border-left: 3px solid #d0d7de; padding-left: 0.8em; margin: 0.8em 0; }
main details > summary { font-weight: 600; list-style: none; }
main details > summary::-webkit-details-marker { display: none; }
main h2, main h3, main h4 { break-after: avoid; }
"#;

/// Turn mdBook's `print.html` into a page that prints well as a PDF: every
/// exercise is expanded and the layout is tightened for A4 pages.
fn prepare_print_page(html: &str) -> String {
    let details = regex::Regex::new(r"<details(\s|>)").unwrap();
    let hint = regex::Regex::new(r"[（(]\s*(点击展开|click to expand)\s*[)）]").unwrap();
    let html = details.replace_all(html, "<details open$1");
    let html = hint.replace_all(&html, "");
    let head = format!("<style>{PDF_CSS}</style></head>");
    html.replace("</head>", &head)
}

/// `file://` URL of a local path; spaces and non-ASCII characters are percent-encoded.
fn file_url(path: &Path) -> String {
    let mut url = String::from("file:///");
    for byte in path.to_string_lossy().replace('\\', "/").bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~/".contains(&byte) {
            url.push(byte as char);
        } else {
            use std::fmt::Write as _;
            let _ = write!(url, "%{byte:02X}");
        }
    }
    url
}

/// mdBook's HTML output reads `## Title {#id}` as a heading with an explicit id
/// (the Chinese editions use it to keep the section links of the English book
/// working). mdbook-epub would print the attribute as text, and an EPUB has no
/// use for the ids, so they are dropped from the copy made for the EPUB.
fn strip_heading_ids(markdown: &str) -> String {
    let attribute = regex::Regex::new(r"^[ \t>]*#{1,6}[ \t].*?[ \t]*\{#[^{}\r\n]*\}[ \t]*$")
        .expect("heading attribute regex");
    let mut out = String::with_capacity(markdown.len());
    let mut fenced = false;
    for line in markdown.split_inclusive('\n') {
        let body = line.trim_end_matches(['\r', '\n']);
        let indent = body.trim_start();
        if indent.starts_with("```") || indent.starts_with("~~~") {
            fenced = !fenced;
        } else if !fenced && attribute.is_match(body) {
            let cut = body.rfind("{#").expect("the regex matched an attribute");
            out.push_str(body[..cut].trim_end());
            out.push_str(&line[body.len()..]);
            continue;
        }
        out.push_str(line);
    }
    out
}

/// A Chromium-based browser that can print headless: `$PDF_BROWSER` if set,
/// then the usual Chrome / Chromium / Edge locations.
fn find_headless_browser() -> Option<PathBuf> {
    if let Ok(path) = env::var("PDF_BROWSER") {
        return Some(PathBuf::from(path));
    }
    let installed = [
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    ]
    .into_iter()
    .map(PathBuf::from)
    .find(|path| path.is_file());
    if installed.is_some() {
        return installed;
    }
    // Linux distributions and CI runners put the browser on PATH.
    for name in [
        "google-chrome",
        "google-chrome-stable",
        "chromium",
        "chromium-browser",
    ] {
        if Command::new(name)
            .arg("--version")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
        {
            return Some(PathBuf::from(name));
        }
    }
    None
}

/// Print every edition to PDF. Returns the number of failures.
fn build_pdfs(options: &PackOptions, editions: &[Edition], dist: &Path) -> u32 {
    let Some(browser) = find_headless_browser() else {
        eprintln!(
            "  ✗ 找不到可以打印 PDF 的浏览器。请安装 Chrome、Edge 或 Chromium，\
             或者用环境变量 PDF_BROWSER 指定它的路径"
        );
        return editions.len() as u32;
    };
    let site = match &options.html_dir {
        Some(dir) => project_root().join(dir),
        None => {
            build_to("site");
            project_root().join("site")
        }
    };

    println!("\n正在打印 PDF → {DIST_DIR}/（每本需要十几秒）\n");

    // A private profile keeps the headless run from touching the browser the
    // user may have open.
    let profile = env::temp_dir().join(format!("xtask-pdf-{}", std::process::id()));
    let mut failures = 0u32;
    for edition in editions {
        // A headless browser now and then exits without writing the file (seen
        // on CI runners), so every print gets a few attempts, each with a fresh
        // profile directory in case the previous browser is still shutting down.
        let mut result = Err(String::new());
        for attempt in 1..=3u32 {
            let attempt_profile = profile.join(format!("{}-{attempt}", edition.file_stem()));
            result = print_pdf(&browser, &site, edition, dist, &attempt_profile);
            let _ = fs::remove_dir_all(&attempt_profile);
            if result.is_ok() {
                break;
            }
            if attempt < 3 {
                eprintln!(
                    "  ! {} 第 {attempt} 次打印没有成功，再试一次",
                    edition.label()
                );
                thread::sleep(Duration::from_secs(2));
            }
        }
        match result {
            Ok(f) => println!("  ✓ {}\n      {}", edition.label(), f.display()),
            Err(e) => {
                eprintln!("  ✗ {} 打印失败：{e}", edition.label());
                failures += 1;
            }
        }
    }
    let _ = fs::remove_dir_all(&profile);
    failures
}

/// Print one edition's `print.html` to `dist/<file stem>.pdf`.
fn print_pdf(
    browser: &Path,
    site: &Path,
    edition: &Edition,
    dist: &Path,
    profile: &Path,
) -> Result<PathBuf, String> {
    let mut folder = site.join(edition.slug);
    if edition.zh {
        folder.push("zh");
    }
    let page = folder.join("print.html");
    let html = fs::read_to_string(&page)
        .map_err(|_| format!("找不到 {}，请先构建网页", page.display()))?;
    // The staged copy stays next to the original so relative CSS and JS keep working.
    let staged = folder.join("print-pdf.html");
    fs::write(&staged, prepare_print_page(&html))
        .map_err(|e| format!("无法写入 {}：{e}", staged.display()))?;

    let dest = dist.join(format!("{}.pdf", edition.file_stem()));
    let status = Command::new(browser)
        .args([
            "--headless",
            "--disable-gpu",
            "--no-sandbox",
            "--no-first-run",
            "--no-pdf-header-footer",
        ])
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg(format!("--print-to-pdf={}", dest.display()))
        .arg(file_url(&staged))
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    let _ = fs::remove_file(&staged);

    status.map_err(|e| format!("无法启动浏览器 {}：{e}", browser.display()))?;
    let size = fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
    if size < 10_000 {
        let _ = fs::remove_file(&dest);
        return Err("浏览器没有生成 PDF".to_string());
    }
    Ok(dest)
}

/// Prepare one chapter's markdown for the EPUB. Everything here changes only the
/// copy made for the e-book, never the sources.
fn epub_markdown(markdown: &str, is_zh: bool) -> String {
    let text = if is_zh { retarget_links(markdown) } else { markdown.to_string() };
    let text = absolutize_cross_book_links(&text);
    let text = replace_icons(&text, is_zh);
    let text = stack_wide_tables(&text);
    split_long_comment_lines(&text, is_zh)
}

/// A link to a sibling book (`../async-book/…`, in a Chinese edition already
/// retargeted to the other book's Chinese edition) leads out of the e-book, so
/// it becomes the public address of the site.
fn absolutize_cross_book_links(markdown: &str) -> String {
    regex::Regex::new(r"\]\((?:\.\./)+([a-z0-9-]+-book)/")
        .expect("cross-book link regex")
        .replace_all(markdown, |caps: &regex::Captures| {
            format!("]({}/{}/", SITE_URL, &caps[1])
        })
        .into_owned()
}

/// Swap the emoji that many e-readers cannot draw (they show as empty boxes)
/// for plain text: the box titles lose their icon, a difficulty dot becomes
/// its word or a bracketed word, and the ✅ / ❌ marks become √ / ×.
fn replace_icons(markdown: &str, is_zh: bool) -> String {
    markdown
        .split('\n')
        .map(|line| {
            let mut text = line.to_string();
            for icon in ["📖", "💡", "📌", "🏋️", "🏋", "🔑", "🔍"] {
                text = text.replace(&format!("{icon} "), "").replace(icon, "");
            }
            for (icon, zh, en) in [
                ("🟢", "入门", "Beginner"),
                ("🟡", "中级", "Intermediate"),
                ("🔴", "高级", "Advanced"),
            ] {
                let word = if is_zh { zh } else { en };
                let label = if is_zh { format!("（{zh}）") } else { format!(" ({en})") };
                text = text
                    .replace(&format!("{icon} {word}"), word)
                    .replace(icon, &label);
            }
            text.replace("❌", "×").replace("✅", "√")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A Markdown table cell row, split on unescaped pipes.
fn split_cells(line: &str) -> Vec<String> {
    let body = line.trim().trim_end_matches('\r');
    let body = body.strip_prefix('|').unwrap_or(body);
    let body = body.strip_suffix('|').unwrap_or(body);
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut escaped = false;
    for ch in body.chars() {
        match ch {
            '\\' if !escaped => escaped = true,
            '|' if !escaped => {
                cells.push(cell.trim().to_string());
                cell = String::new();
            }
            _ => {
                // `\|` is an escaped pipe inside a cell; other backslashes stay
                if escaped && ch != '|' {
                    cell.push('\\');
                }
                escaped = false;
                cell.push(ch);
            }
        }
    }
    if escaped {
        cell.push('\\');
    }
    cells.push(cell.trim().to_string());
    cells
}

fn is_separator_row(line: &str) -> bool {
    let cells = split_cells(line);
    !cells.is_empty()
        && cells
            .iter()
            .all(|c| !c.is_empty() && c.trim_start_matches(':').trim_end_matches(':').chars().all(|ch| ch == '-'))
}

fn has_cjk(text: &str) -> bool {
    text.chars()
        .any(|c| matches!(c as u32, 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0x3000..=0x303F | 0xFF00..=0xFF60))
}

/// A table with three or more columns is squeezed into unreadable columns on a
/// small screen. In the EPUB each of its rows becomes one list item: the first
/// cell is the title, the other cells follow with their column header as label.
/// Two-column tables stay tables (their CSS lets the cells wrap).
fn stack_wide_tables(markdown: &str) -> String {
    let lines: Vec<&str> = markdown.split('\n').collect();
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    let mut fenced = false;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        let starts_table = !fenced
            && line.starts_with('|')
            && i + 1 < lines.len()
            && lines[i + 1].starts_with('|')
            && is_separator_row(lines[i + 1]);
        if !starts_table {
            out.push(line.to_string());
            i += 1;
            continue;
        }
        let header = split_cells(line);
        let mut end = i + 2;
        while end < lines.len() && lines[end].starts_with('|') {
            end += 1;
        }
        if header.len() >= 3 {
            for row in &lines[i + 2..end] {
                let cells = split_cells(row);
                let cell = |col: usize| cells.get(col).cloned().unwrap_or_default();
                out.push(format!("- **{}**<br />", cell(0)));
                for col in 1..header.len() {
                    let colon = if has_cjk(&header[col]) { "：" } else { ": " };
                    let last = col + 1 == header.len();
                    out.push(format!(
                        "  **{}**{}{}{}",
                        header[col],
                        colon,
                        cell(col),
                        if last { "" } else { "<br />" }
                    ));
                }
            }
        } else {
            out.extend(lines[i..end].iter().map(|l| l.to_string()));
        }
        i = end;
    }
    out.join("\n")
}

/// Width of a line in monospace columns: a CJK character counts as two.
fn display_width(text: &str) -> usize {
    text.chars()
        .map(|c| {
            if matches!(c as u32, 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0x3000..=0x303F | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6) {
                2
            } else {
                1
            }
        })
        .sum()
}

/// A `//` comment that sits at the end of an over-long code line is moved to
/// its own line above the code. A Chinese comment that adds a long parenthetical
/// gloss after the quoted compiler message gets that gloss on a second line.
fn split_gloss(comment: &str, indent: &str, is_zh: bool) -> Vec<String> {
    let full = format!("{indent}{comment}");
    if !is_zh || display_width(comment) <= 100 || !comment.ends_with('）') || !comment.contains('（') {
        return vec![full];
    }
    // the last `（` from which the parentheses balance exactly to the end of the line
    let chars: Vec<char> = comment.chars().collect();
    let split = (0..chars.len())
        .rev()
        .find(|&start| {
            if chars[start] != '（' {
                return false;
            }
            let mut depth = 0i32;
            for &ch in &chars[start..] {
                match ch {
                    '（' => depth += 1,
                    '）' => depth -= 1,
                    _ => {}
                }
                if depth < 0 {
                    return false;
                }
            }
            depth == 0
        });
    match split {
        Some(start) => {
            let head: String = chars[..start].iter().collect();
            let tail: String = chars[start..].iter().collect();
            vec![
                format!("{indent}{}", head.trim_end()),
                format!("{indent}// {tail}"),
            ]
        }
        None => vec![full],
    }
}

fn split_long_comment_lines(markdown: &str, is_zh: bool) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut fenced = false;
    let mut in_code = false;
    for line in markdown.split('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            fenced = !fenced;
            let info = trimmed.trim_start_matches('`').trim();
            in_code = fenced && matches!(info, "rust" | "rust,ignore" | "js" | "javascript" | "ts");
            out.push(line.to_string());
            continue;
        }
        let body = line.trim_end_matches('\r');
        if !in_code || display_width(body) <= 84 {
            out.push(body.to_string());
            continue;
        }
        let indent = body[..body.len() - body.trim_start().len()].to_string();
        // the last `//` that follows at least two spaces of code
        let trailing = body.rmatch_indices("//").find(|(pos, _)| {
            let before = body[..*pos].trim_end();
            !before.is_empty()
                && !before.starts_with("//")
                && body[..*pos].len() - before.len() >= 2
        });
        if let Some((pos, _)) = trailing {
            let comment = body[pos..].trim_start();
            out.extend(split_gloss(comment, &indent, is_zh));
            out.push(body[..pos].trim_end().to_string());
        } else if body.trim_start().starts_with("//") {
            out.extend(split_gloss(body.trim_start(), &indent, is_zh));
        } else {
            out.push(body.to_string());
        }
    }
    out.join("\n")
}

/// Build EPUB for a single book (English or Chinese).
///
/// For Chinese: renders Mermaid diagrams to PNG, replaces code blocks with image references.
/// For English: builds directly from book.toml.
fn build_single_epub(
    book_dir: &Path,
    slug: &str,
    title: &str,
    is_zh: bool,
    output_dir: &Path,
) -> Result<PathBuf, String> {
    // Create temp build dir
    let work = book_dir.join(".epub-work");
    if work.exists() {
        fs::remove_dir_all(&work).map_err(|e| format!("clean work dir: {e}"))?;
    }
    let src_dir = work.join("src");
    let images_dir = src_dir.join("images");
    fs::create_dir_all(&images_dir).map_err(|e| format!("create dirs: {e}"))?;

    // Determine source markdown directory
    let md_src = if is_zh {
        book_dir.join("src-zh")
    } else {
        book_dir.join("src")
    };

    // Copy and process markdown files. Sources may be checked out with CRLF line
    // endings (git's autocrlf on Windows), so the fence match must allow `\r`.
    let mut mermaid_counter = 0usize;
    let mermaid_re = regex::Regex::new(r"(?s)```mermaid\r?\n(.*?)```").unwrap();

    let mut md_files: Vec<(String, PathBuf)> = Vec::new();
    for entry in fs::read_dir(&md_src).map_err(|e| format!("read src: {e}"))? {
        let entry = entry.map_err(|e| format!("read entry: {e}"))?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.ends_with(".md") {
            md_files.push((name, entry.path()));
        }
    }
    md_files.sort_by(|a, b| a.0.cmp(&b.0));

    for (name, path) in &md_files {
        let content = fs::read_to_string(path).map_err(|e| format!("read {name}: {e}"))?;
        let content = strip_heading_ids(&content);
        let content = epub_markdown(&content, is_zh);
        let processed = if mermaid_re.is_match(&content) {
            process_mermaid_blocks(&content, &mut mermaid_counter, &images_dir, &mermaid_re)
        } else {
            content
        };
        fs::write(src_dir.join(name), processed).map_err(|e| format!("write {name}: {e}"))?;
    }

    // Write CSS and the chapter template (with the edition's language)
    fs::write(work.join("epub-code.css"), EPUB_CSS).map_err(|e| format!("write css: {e}"))?;
    let lang = if is_zh { "zh-CN" } else { "en" };
    fs::write(
        work.join("index.hbs"),
        EPUB_INDEX_TEMPLATE.replace("{lang}", lang),
    )
    .map_err(|e| format!("write index.hbs: {e}"))?;

    // Write book.toml
    // NOTE: mdbook-epub uses the title as the EPUB filename, so it must not
    // contain `/`, `\` or `:`. Swap them for the full-width look-alikes so a
    // title such as "Rust for C/C++ Programmers" stays readable in the file.
    let safe_title = title
        .replace('/', "／")
        .replace('\\', "＼")
        .replace(':', "：");
    let lang = if is_zh { "zh-CN" } else { "en" };
    let book_toml = format!(
        r#"[book]
title = "{safe_title}"
authors = ["Rust Training Team"]
language = "{lang}"
src = "src"

[build]
build-dir = "book-epub"

[output.epub]
additional-css = ["epub-code.css"]
use-default-css = false
index-template = "index.hbs"

[output.html]
default-theme = "light"
additional-css = ["epub-code.css"]
"#
    );
    fs::write(work.join("book.toml"), book_toml).map_err(|e| format!("write book.toml: {e}"))?;

    // Run mdbook build — use status() (not output()) because mdbook-epub
    // communicates via STDIN/STDOUT pipe with mdbook.
    let status = Command::new("mdbook")
        .arg("build")
        .current_dir(&work)
        .status()
        .map_err(|e| format!("run mdbook: {e}"))?;

    if !status.success() {
        // Keep work dir for debugging
        return Err(format!(
            "mdbook build failed (work dir: {})",
            work.display()
        ));
    }

    // Find and copy EPUB file
    let epub_build_dir = work.join("book-epub").join("epub");
    let suffix = if is_zh { "-zh" } else { "" };
    let dest_name = format!("{slug}{suffix}.epub");
    let dest = output_dir.join(&dest_name);

    let mut found_epub = false;
    if epub_build_dir.exists() {
        for entry in fs::read_dir(&epub_build_dir).map_err(|e| format!("read epub dir: {e}"))? {
            let entry = entry.map_err(|e| format!("read epub entry: {e}"))?;
            let src = entry.path();
            if src.extension().and_then(|e| e.to_str()) == Some("epub") {
                let meta = fs::metadata(&src).map_err(|e| format!("stat epub: {e}"))?;
                if meta.len() < 1000 {
                    continue;
                }
                fs::copy(&src, &dest).map_err(|e| format!("copy epub: {e}"))?;
                found_epub = true;
                break;
            }
        }
    }

    // Clean up temp dir
    let _ = fs::remove_dir_all(&work);

    if found_epub {
        Ok(dest)
    } else {
        Err("no valid EPUB file produced".to_string())
    }
}

/// Replace ```mermaid blocks with rendered PNG images
fn process_mermaid_blocks(
    content: &str,
    counter: &mut usize,
    images_dir: &Path,
    re: &regex::Regex,
) -> String {
    re.replace_all(content, |caps: &regex::Captures| {
        *counter += 1;
        let mermaid_code = caps
            .get(1)
            .map(|m| m.as_str().trim().replace("\r\n", "\n"))
            .unwrap_or_default();
        let keep_as_code = || format!("```mermaid\n{}\n```", mermaid_code);
        if MERMAID_FAILURES.load(Ordering::SeqCst) >= MERMAID_FAILURE_LIMIT {
            eprintln!(
                "    [mermaid] 图 {}：渲染服务不可用，保留为代码块",
                *counter
            );
            return keep_as_code();
        }
        match render_mermaid_to_png(&mermaid_code, *counter, images_dir) {
            Some(rel_path) => format!("![流程图 {}]({})", *counter, rel_path),
            None => keep_as_code(),
        }
    })
    .into_owned()
}

/// Diagram renders that failed in a row. Once this many fail in a row the
/// rendering service is treated as unreachable and the remaining diagrams stay
/// as code blocks, so a build never waits minutes per diagram for nothing.
static MERMAID_FAILURES: AtomicUsize = AtomicUsize::new(0);
const MERMAID_FAILURE_LIMIT: usize = 5;

/// Render Mermaid code to PNG via the mermaid.ink API (3 retries)
fn render_mermaid_to_png(mermaid_code: &str, idx: usize, images_dir: &Path) -> Option<String> {
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};

    let encoded = URL_SAFE_NO_PAD.encode(mermaid_code.as_bytes());
    // The base URL can be pointed at a self-hosted renderer with `MERMAID_INK_URL`.
    let base =
        env::var("MERMAID_INK_URL").unwrap_or_else(|_| "https://mermaid.ink/img/".to_string());
    let url = format!("{base}{encoded}");
    let img_path = images_dir.join(format!("mermaid-{:02}.png", idx));

    for attempt in 1..=3u32 {
        match ureq::get(&url)
            .set("User-Agent", "Mozilla/5.0")
            .timeout(Duration::from_secs(30))
            .call()
        {
            Ok(resp) => {
                let mut reader = resp.into_reader();
                let mut buf = Vec::new();
                if std::io::Read::read_to_end(&mut reader, &mut buf).is_ok()
                    && buf.len() > 200
                    && fs::write(&img_path, &buf).is_ok()
                {
                    MERMAID_FAILURES.store(0, Ordering::SeqCst);
                    println!("    [mermaid] rendered diagram {}", idx);
                    return Some(format!("images/mermaid-{:02}.png", idx));
                }
                if attempt < 3 {
                    thread::sleep(Duration::from_secs(2));
                }
            }
            Err(_) => {
                if attempt < 3 {
                    thread::sleep(Duration::from_secs(2));
                }
            }
        }
    }
    eprintln!(
        "    [mermaid] FAILED diagram {}, keeping as code block",
        idx
    );
    let failures = MERMAID_FAILURES.fetch_add(1, Ordering::SeqCst) + 1;
    if failures == MERMAID_FAILURE_LIMIT {
        eprintln!(
            "    [mermaid] 连续 {failures} 张图渲染失败，{base} 看起来不可用；\
             其余流程图将保留为代码块，不中断打包"
        );
    }
    None
}

// ── clean ────────────────────────────────────────────────────────────

fn cmd_clean() -> Step {
    let root = project_root();
    for dir_name in ["site", "docs", DIST_DIR] {
        let dir = root.join(dir_name);
        if dir.exists() {
            fs::remove_dir_all(&dir).expect("failed to remove dir");
            println!("已删除 {dir_name}/");
        }
    }
    // Staging directory of the Chinese editions, left behind by an interrupted build.
    for book in ZH_BOOKS {
        let zh_work = root.join(book.slug).join(".mdbook-zh-work");
        if zh_work.exists() {
            fs::remove_dir_all(&zh_work).expect("failed to remove zh work dir");
            println!("已删除 {}/.mdbook-zh-work/", book.slug);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        absolutize_cross_book_links, replace_icons, retarget_links, split_cells,
        split_long_comment_lines, stack_wide_tables, strip_heading_ids,
    };

    #[test]
    fn zh_links_to_sibling_books_point_at_their_chinese_editions() {
        // Every book has a Chinese edition, so each retargeted link gets `zh/`.
        let markdown = "见 [异步 Rust](../async-book/) 和 [Pin](../async-book/ch04-pin-and-unpin.html#pin)\n```text\n](../async-book/)\n```\n[本站章节](ch02.md) [仓库路径](../../async-book/src/ch04.md) [上级](../SUMMARY.md)\n";
        assert_eq!(
            retarget_links(markdown),
            "见 [异步 Rust](../../async-book/zh/) 和 [Pin](../../async-book/zh/ch04-pin-and-unpin.html#pin)\n```text\n](../async-book/)\n```\n[本站章节](ch02.md) [仓库路径](../../async-book/src/ch04.md) [上级](../SUMMARY.md)\n"
        );
    }

    #[test]
    fn heading_ids_are_removed_only_from_headings() {
        let markdown = "## 元组和解构 {#tuples-and-destructuring}\r\n\r\ntext {#keep}\r\n> ### 引用里的标题 {#quoted}\n\r\n```rust\r\n// 代码里的 {#not-a-heading}\r\n## 也在代码里 {#no}\r\n```\r\n\r\n### 没有属性的标题\r\n";
        assert_eq!(
            strip_heading_ids(markdown),
            "## 元组和解构\r\n\r\ntext {#keep}\r\n> ### 引用里的标题\n\r\n```rust\r\n// 代码里的 {#not-a-heading}\r\n## 也在代码里 {#no}\r\n```\r\n\r\n### 没有属性的标题\r\n"
        );
    }

    #[test]
    fn emoji_become_plain_text_in_the_epub() {
        let zh = "> **📖 名词解释**（看不懂没关系）\n\
                  > **难度：** 🟡 中级\n\
                  <summary><strong>🏋️ 练习：修复</strong>（点击展开）</summary>\n\
                  <summary>🔑 参考答案</summary>\n\
                  > 📌 **另请参阅：** [第 7.1 章]\n\
                  **1. 引言与动机** 🟢\n\
                  // ❌ error[E0382]：用了被移走的值\n\
                  println!(\"✅ 没问题\");";
        assert_eq!(
            replace_icons(zh, true),
            "> **名词解释**（看不懂没关系）\n\
             > **难度：** 中级\n\
             <summary><strong>练习：修复</strong>（点击展开）</summary>\n\
             <summary>参考答案</summary>\n\
             > **另请参阅：** [第 7.1 章]\n\
             **1. 引言与动机** （入门）\n\
             // × error[E0382]：用了被移走的值\n\
             println!(\"√ 没问题\");"
        );
        assert_eq!(
            replace_icons("> **Difficulty:** 🟡 Intermediate\n| 🟢 | done", false),
            "> **Difficulty:** Intermediate\n|  (Beginner) | done"
        );
    }

    #[test]
    fn wide_tables_become_lists_and_narrow_tables_stay() {
        let markdown = "| 工具 | 作用 | 对应的 Node 工具 |\n|---|---|---|\n\
                        | cargo | 管家工具 | npm |\n| `mdbook` | 生成书 \\| 网站 | — |\n\n\
                        | JavaScript | Rust |\n|---|---|\n| `a.slice(1, 3)` | `&a[1..3]` |\n\n\
                        ```text\n| a | b | c |\n|---|---|---|\n| 1 | 2 | 3 |\n```";
        assert_eq!(
            stack_wide_tables(markdown),
            "- **cargo**<br />\n  **作用**：管家工具<br />\n  **对应的 Node 工具**：npm\n\
             - **`mdbook`**<br />\n  **作用**：生成书 | 网站<br />\n  **对应的 Node 工具**：—\n\n\
             | JavaScript | Rust |\n|---|---|\n| `a.slice(1, 3)` | `&a[1..3]` |\n\n\
             ```text\n| a | b | c |\n|---|---|---|\n| 1 | 2 | 3 |\n```"
        );
        let english = "| Tool | What it does |\n|---|---|\n| cargo | builds |\n";
        assert_eq!(stack_wide_tables(english), english);
        assert_eq!(split_cells("| a \\| b | c |"), vec!["a | b", "c"]);
    }

    #[test]
    fn long_trailing_comments_move_above_the_code() {
        let gloss = "（在枚举 `Status` 里找不到叫 `Paused` 的变体、函数或常量，检查一下是不是拼错了）";
        let long = format!(
            "    let other = Status::Paused;   // ❌ error[E0599]: no variant found for enum `Status`{gloss}"
        );
        let markdown = format!(
            "```rust\nfn main() {{\n{long}\n    let short = 1;   // fine\n}}\n```\n\n```text\n{long}\n```"
        );
        let expected = format!(
            "```rust\nfn main() {{\n    // ❌ error[E0599]: no variant found for enum `Status`\n    // {gloss}\n    let other = Status::Paused;\n    let short = 1;   // fine\n}}\n```\n\n```text\n{long}\n```"
        );
        assert_eq!(split_long_comment_lines(&markdown, true), expected);
        // the English edition keeps a long quoted message on one line above the code
        let en = "```rust\nfoo();  // error[E0599]: a long English compiler message that goes on and on and on and on and on\n```";
        assert_eq!(
            split_long_comment_lines(en, false),
            "```rust\n// error[E0599]: a long English compiler message that goes on and on and on and on and on\nfoo();\n```"
        );
    }

    #[test]
    fn cross_book_links_in_an_epub_point_at_the_site() {
        assert_eq!(
            absolutize_cross_book_links("见 [Async Rust](../async-book/) 和 [Pin](../async-book/ch04-pin-and-unpin.html#pin)"),
            "见 [Async Rust](https://hearsay316.github.io/RustTraining/async-book/) 和 [Pin](https://hearsay316.github.io/RustTraining/async-book/ch04-pin-and-unpin.html#pin)"
        );
        // a Chinese edition is retargeted first, so the link leads to the other Chinese edition
        let zh = retarget_links("见 [异步 Rust](../async-book/)");
        assert_eq!(
            absolutize_cross_book_links(&zh),
            "见 [异步 Rust](https://hearsay316.github.io/RustTraining/async-book/zh/)"
        );
    }
}
