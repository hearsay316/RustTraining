#!/usr/bin/env bash
# Publish the packaged books (dist/*.epub, dist/*.pdf) as a versioned release.
#
# Every run makes a release of its own — v1, v2, … — like any versioned
# project: earlier versions stay downloadable on the Releases page, and the
# newest one is marked "Latest". Readers get the newest build from
#   https://github.com/<owner>/<repo>/releases/latest/download/<slug>[-zh].pdf
#
# A run is safe to repeat: a commit that already has a version gets that
# release refreshed instead of a second one. The first run after this scheme
# starts keeps the build that the old "books-latest" release held as v1.
#
# Needs gh (a GitHub runner has it) and these variables:
#   GH_TOKEN         token with permission to create tags and releases
#   GH_REPOSITORY    <owner>/<repo>
#   GH_SHA           the commit that was built
#   GH_SERVER_URL    optional, https://github.com by default
set -euo pipefail

: "${GH_TOKEN:?GH_TOKEN is required}"
: "${GH_REPOSITORY:?GH_REPOSITORY is required}"
: "${GH_SHA:?GH_SHA is required}"
server="${GH_SERVER_URL:-https://github.com}"

api() { gh api "repos/$GH_REPOSITORY/$1" "${@:2}"; }

# The commit a tag points at, or nothing when there is no such tag.
tag_sha() { api "git/ref/tags/$1" --jq .object.sha 2>/dev/null || true; }

# The numbers of the versions published so far, lowest first.
version_numbers() {
  gh release list --limit 200 --json tagName --jq '.[].tagName' \
    | sed -n 's/^v\([0-9]\{1,\}\)$/\1/p' | sort -n
}

# The version tag that points at the given commit, if there is one.
version_of() {
  local n
  for n in $(version_numbers); do
    if [ "$(tag_sha "v$n")" = "$1" ]; then
      echo "v$n"
      return 0
    fi
  done
  return 1
}

# Release notes. $1 is "version" (lists the commits made since the previous
# one), "kept" (the build archived from "books-latest"; it lists no files,
# because dist/ holds the new build) or "latest"; $2 is the commit built.
write_notes() {
  local base="$server/$GH_REPOSITORY/releases/download/$tag" commit="$2"
  {
    echo "- 版本：\`$version\`"
    if [ "$1" = "kept" ]; then
      echo "- 保留时间：\`$(date -u '+%Y-%m-%d %H:%M UTC')\`"
    else
      echo "- 构建时间：\`$(date -u '+%Y-%m-%d %H:%M UTC')\`"
    fi
    echo "- 对应提交：\`$commit\`"
    if [ "$1" = "version" ] && [ -n "$previous" ]; then
      echo
      echo "相对上一版（$previous）的改动："
      echo
      git log --no-merges --format='- `%h` %s' "$previous_commit..$commit" | head -20
    fi
    echo
    echo "中文版的文件名带 \`-zh\`，例如 \`async-book-zh.pdf\`。"
    if [ "$1" != "kept" ]; then
      echo
      echo "| 文件 | 大小 |"
      echo "|---|---|"
      local file name mb
      for file in dist/*.epub dist/*.pdf; do
        name="$(basename "$file")"
        mb=$(( ($(stat -c %s "$file") + 999999) / 1000000 ))
        echo "| [$name]($base/$name) | ${mb} MB |"
      done
    fi
  }
}

# 1. Keep the build that the old "books-latest" release holds, unless it
#    already is a version or is this very commit.
last="$(version_numbers | tail -1)"
next=$(( ${last:-0} + 1 ))
latest_sha="$(tag_sha books-latest)"
if [ -n "$latest_sha" ] && [ "$latest_sha" != "$GH_SHA" ] && ! version_of "$latest_sha" >/dev/null; then
  tag="v$next"
  version="$tag"
  api git/refs -f ref="refs/tags/$tag" -f sha="$latest_sha" --silent
  write_notes kept "$latest_sha" > notes-kept.md
  gh release edit books-latest --tag "$tag" --title "$tag" --notes-file notes-kept.md
  api git/refs/tags/books-latest -X DELETE --silent
  echo "kept the previous build as $tag"
  next=$((next + 1))
fi

# 2. This build: the version it already has (a repeated run), or the next one.
tag="$(version_of "$GH_SHA" || true)"
if [ -z "$tag" ]; then
  tag="v$next"
  echo "publishing $tag"
else
  echo "this commit already is $tag; refreshing it"
fi
version="$tag"
previous="v$(( ${tag#v} - 1 ))"
previous_commit="$(tag_sha "$previous")"
# The notes list the commits since then, which needs that commit locally.
if [ -z "$previous_commit" ] || ! git cat-file -e "$previous_commit^{commit}" 2>/dev/null; then
  previous=""
fi

# 3. The release. A new version becomes the "Latest" one; refreshing an older
#    version leaves "Latest" where it is.
write_notes version "$GH_SHA" > notes.md
if gh release view "$tag" >/dev/null 2>&1; then
  gh release edit "$tag" --notes-file notes.md
  gh release upload "$tag" dist/*.epub dist/*.pdf --clobber
else
  gh release create "$tag" --target "$GH_SHA" --latest \
    --notes-file notes.md dist/*.epub dist/*.pdf
fi
echo "$tag is published"
