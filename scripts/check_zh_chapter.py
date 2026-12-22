#!/usr/bin/env python3
"""检查中文版章节的改写有没有碰坏东西。

用法：
    python scripts/check_zh_chapter.py 书稿/某章.md                # 和 git 里的上一版比
    python scripts/check_zh_chapter.py 原文.md 改写后.md            # 比较两个文件

只允许“讲法”变化，下面这些必须原样保留：
  - 代码块的数量、顺序、语言标记；rust / csharp / js / ts 等代码块里除注释外的每一个字符
  - 其他代码块（text、toml、json 等）的整个内容
  - mermaid 流程图的结构（只能改双引号里的文字，以及 graph / flowchart 的 |连线文字|；
    时序图和状态图里冒号后面的说明文字、participant … as 后面的名字也可以翻译）
  - 标题的数量和层级、每章第一行的章标题、链接地址、表格的行列数、HTML 标签
    （英译中时章标题一起翻译，是唯一的例外）
  - 加粗标记要能生效：加粗内容以标点开头或结尾时，外侧必须留一个空格，
    否则构建后会把 ** 原样印在页面上
最后是 RESULT: OK 才算通过。另外会打印两条不影响结果的提醒：新稿正文里找不到的数字
（确认没有漏译），以及中英文稿的篇幅比例（改写规范建议不超过 1.7）。
"""
import collections
import re
import subprocess
import sys
import unicodedata

FENCE_RE = re.compile(r"^ {0,3}(`{3,}|~{3,})(.*)$")
CJK = re.compile(r"[\u4e00-\u9fff]")
BOLD_RE = re.compile(r"\*\*(.+?)\*\*")
ASCII_PUNCT = set("!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~")


def parse(text):
    """把 markdown 拆成代码块和正文；正文里的代码块位置留空行，保持行号对应。"""
    lines = text.split("\n")
    blocks, prose = [], []
    i = 0
    while i < len(lines):
        m = FENCE_RE.match(lines[i])
        if m:
            fence, info = m.group(1), m.group(2).strip()
            close_re = re.compile(r"^ {0,3}%s+\s*$" % (len(fence) * re.escape(fence[0])))
            body, j = [], i + 1
            while j < len(lines) and not close_re.match(lines[j]):
                body.append(lines[j])
                j += 1
            blocks.append((info, "\n".join(body)))
            prose.extend([""] * (1 + len(body) + (1 if j < len(lines) else 0)))
            i = j + 1
        else:
            prose.append(lines[i])
            i += 1
    return blocks, "\n".join(prose)


def strip_comments(src, lang):
    """去掉 // 和 /* */ 注释（能识别字符串，不会把字符串里的 // 当注释）。"""
    out, i, n = [], 0, len(src)
    while i < n:
        c, two = src[i], src[i:i + 2]
        if two == "//":
            j = src.find("\n", i)
            j = n if j < 0 else j
            out.append(" ")
            i = j
        elif two == "/*":
            depth, j = 1, i + 2
            while j < n and depth:
                if src[j:j + 2] == "/*":
                    depth, j = depth + 1, j + 2
                elif src[j:j + 2] == "*/":
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            out.append(" ")
            i = j
        elif lang == "rust" and c == "b" and src[i + 1:i + 2] == "'":
            out.append(src[i:i + 4])
            i += 4
        elif lang == "rust" and c in "rb" and re.match(r'b?r#*"', src[i:]):
            m = re.match(r"(b?r)(#*)\"", src[i:])
            end = src.find('"' + m.group(2), i + m.end()) + 1 + len(m.group(2))
            out.append(src[i:end])
            i = end
        elif lang == "rust" and (c == "'" or (c == "b" and src[i + 1:i + 2] == "'")):
            start = i + (2 if c == "b" else 1)
            if src[start:start + 1] == "\\":
                j = src.find("'", start + 1)
            elif src[start + 1:start + 2] == "'":
                j = start + 1
            else:
                j = -1  # 生命周期标记，不是字符
            if j < 0:
                out.append(c)
                i += 1
            else:
                out.append(src[i:j + 1])
                i = j + 1
        elif lang == "c" and src[i:i + 3] == '"""':
            end = src.find('"""', i + 3)
            end = n if end < 0 else end + 3
            out.append(src[i:end])
            i = end
        elif c in '$@"' and (c == '"' or src[i + 1:i + 2] == '"'):
            quote = re.match(r'\$*@?"', src[i:]).group(0)
            j = i + len(quote)
            while j < n:
                if src[j] == "\\" and quote != '@"':
                    j += 2
                elif src.startswith('"', j) and (quote != '@"' or src[j + 1:j + 2] != '"'):
                    j += 1
                    break
                else:
                    j += 1
            out.append(src[i:j])
            i = j
        else:
            out.append(c)
            i += 1
    return " ".join("".join(out).split())


def code_norm(body, info):
    lang = info.split(",")[0].strip().lower()
    if lang == "rust":
        return strip_comments(body, "rust")
    if lang in ("csharp", "c", "cpp", "java", "js", "javascript", "ts", "typescript", "go", "kotlin", "swift"):
        return strip_comments(body, "c")
    return " ".join(body.split())


SEQ_HEADER = re.compile(r"^\s*(participant|actor)\s+\S+\s+as\s+(.*)$", re.I)
SEQ_BLOCK = re.compile(r"^\s*(loop|alt|else|opt|par|and|break|critical|option|rect|box|title)\b\s*(.*)$", re.I)
STATE_NOTE_START = re.compile(r"^\s*note\s+(right|left)\s+of\s+\S+\s*$", re.I)


def sequence_line(line):
    """时序图的一行：说明文字换成 §，其余（参与者编号、箭头、关键字）留着。"""
    m = SEQ_HEADER.match(line)
    if m:
        return f"{m.group(1).lower()} §"
    if ":" in line:
        return line.split(":", 1)[0] + ":§"
    m = SEQ_BLOCK.match(line)
    if m:
        return m.group(1).lower() + (" §" if m.group(2).strip() else "")
    return line


def state_line(line, in_note):
    """状态图的一行：连线上的说明文字换成 §。返回 (这一行, 是否在多行注释里)。"""
    s = line.strip()
    if in_note:
        return "§", not re.match(r"^end\s+note$", s, re.I)
    if STATE_NOTE_START.match(line):
        return "§", True
    if "-->" in line:
        return re.sub(r"(-->[^:]*?):.*$", r"\1:§", line, count=1), False
    m = re.match(r"^\s*(title|description)\b\s*(.*)$", line, re.I)
    if m:
        return m.group(1).lower() + (" §" if m.group(2).strip() else ""), False
    return line, False


def mermaid_norm(body):
    """把流程图里的文字抹掉，只留下结构。"""
    kind = body.strip().split("\n", 1)[0].strip().lower()
    s = re.sub(r'"(?:[^"\\]|\\.)*"', '"§"', body)
    s = re.sub(r"`[^`\n]*`", "`§`", s)
    s = "\n".join(l for l in s.splitlines() if not l.strip().startswith("%%"))
    if kind.startswith(("graph", "flowchart")):
        s = re.sub(r"\|[^|]*\|", "|§|", s)
    elif kind.startswith("sequencediagram"):
        s = "\n".join(sequence_line(l) for l in s.splitlines())
    elif kind.startswith("statediagram"):
        out, in_note = [], False
        for l in s.splitlines():
            l, in_note = state_line(l, in_note)
            out.append(l)
        s = "\n".join(out)
    return " ".join(s.split())


def numbers(prose):
    """正文里出现的数字（代码块和行内代码里的不算）。"""
    return set(re.findall(r"\d+(?:[.,:]\d+)*", no_code(prose)))


def no_code(prose):
    return re.sub(r"`[^`\n]*`", "", prose)


def tables(prose):
    shape, current = [], []
    for line in prose.split("\n") + [""]:
        if line.lstrip().startswith("|"):
            current.append(len(re.split(r"(?<!\\)\|", line.strip())))
        elif current:
            shape.append(current)
            current = []
    return shape


def headings(prose):
    return [len(m.group(1)) for m in re.finditer(r"^ {0,3}(#{1,6})\s", prose, re.M)]


def links(prose):
    return sorted(re.findall(r"\]\(([^)\s]+)", prose) + re.findall(r"^\s{0,3}\[[^\]]+\]:\s*(\S+)", prose, re.M))


def is_punct(ch):
    return ch != "" and (ch in ASCII_PUNCT or unicodedata.category(ch).startswith("P"))


def is_letter(ch):
    """既不是标点也不是空白的字符（汉字算）。"""
    return ch != "" and not ch.isspace() and not is_punct(ch)


def broken_bold(prose):
    """数一数有多少处 **加粗** 渲染不出来。markdown 解析器只在加粗内容不以标点开头、
    不以标点结尾时才把 ** 当成加粗标记，否则要求外侧紧挨着的是空格或标点。
    中文句子词与词之间没有空格，“运行在**主机（host）**上”就会把星号原样印出来。"""
    count = 0
    for line in prose.split("\n"):
        if "**" not in line:
            continue
        # 行内代码和链接地址里面的星号不是加粗标记
        protected = [False] * len(line)
        for pattern in (r"`[^`]*`", r"\]\([^)]*\)"):
            for m in re.finditer(pattern, line):
                for i in range(*m.span()):
                    protected[i] = True
        for m in BOLD_RE.finditer(line):
            if protected[m.start()] or protected[m.end() - 1]:
                continue
            inner = m.group(1)
            before = line[m.start() - 1] if m.start() else ""
            after = line[m.end()] if m.end() < len(line) else ""
            if (is_letter(before) and is_punct(inner[0])) or (is_punct(inner[-1]) and is_letter(after)):
                count += 1
    return count


def check(orig, new):
    problems = []
    ob, op = parse(orig)
    nb, np = parse(new)
    if [b[0] for b in ob] != [b[0] for b in nb]:
        problems.append(f"代码块的数量或语言标记变了：{[b[0] for b in ob]} -> {[b[0] for b in nb]}")
    else:
        for k, ((info, a), (_, b)) in enumerate(zip(ob, nb), 1):
            if info.split(",")[0].strip().lower() == "mermaid":
                if mermaid_norm(a) != mermaid_norm(b):
                    problems.append(f"第 {k} 个代码块（mermaid）：流程图的结构变了")
            elif code_norm(a, info) != code_norm(b, info):
                problems.append(f"第 {k} 个代码块（{info or '无标记'}）：代码变了")
    if headings(op) != headings(np):
        problems.append(f"标题的数量或层级变了：{headings(op)} -> {headings(np)}")
    first = lambda t: next((l for l in t.split("\n") if l.strip()), "")
    if first(orig).startswith("# ") and first(orig) != first(new):
        # 英译中时章标题一起翻译；原本就是中文的标题不许改
        translated = not CJK.search(first(orig)) and CJK.search(first(new))
        if not translated:
            problems.append("章标题变了")
    if links(op) != links(np):
        problems.append(f"链接地址变了：少了 {sorted(set(links(op)) - set(links(np)))}，多了 {sorted(set(links(np)) - set(links(op)))}")
    tags = lambda p: collections.Counter(re.findall(r"</?([a-zA-Z][a-zA-Z0-9]*)\b[^>]*>", no_code(p)))
    if tags(op) != tags(np):
        problems.append(f"HTML 标签变了：{dict(tags(op) - tags(np))} -> {dict(tags(np) - tags(op))}")
    if tables(op) != tables(np):
        problems.append("表格的数量或行列数变了")
    broken = broken_bold(np)
    if broken:
        problems.append(f"有 {broken} 处 **加粗** 不会生效（加粗内容以标点开头或结尾时，外侧要留一个空格）")
    return problems


def main(argv):
    if len(argv) == 2:
        path = argv[1].replace("\\", "/")
        orig = subprocess.run(["git", "show", f"HEAD:{path}"], capture_output=True).stdout.decode("utf-8")
        new = open(path, encoding="utf-8").read()
    elif len(argv) == 3:
        orig = open(argv[1], encoding="utf-8").read()
        new = open(argv[2], encoding="utf-8").read()
    else:
        print(__doc__.strip())
        return 2
    orig, new = orig.replace("\r\n", "\n"), new.replace("\r\n", "\n")
    print(f"行数 {orig.count(chr(10))} -> {new.count(chr(10))}，字数 {len(orig)} -> {len(new)}")
    problems = check(orig, new)
    lost = sorted(numbers(parse(orig)[1]) - numbers(parse(new)[1]), key=lambda n: (len(n), n))
    if lost:
        shown = "、".join(lost[:30]) + ("……" if len(lost) > 30 else "")
        print(f"提醒：这 {len(lost)} 个数字原稿正文里有、新稿正文里没找到，请确认不是漏译：{shown}")
    if len(new) / max(1, len(orig)) > 1.7:
        print(f"提醒：篇幅比例 {len(new) / max(1, len(orig)):.2f}（改写规范建议不超过 1.7），看看有没有重复的讲解可以精简")
    print("RESULT: OK" if not problems else "RESULT: PROBLEMS")
    for p in problems:
        print("  -", p)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
