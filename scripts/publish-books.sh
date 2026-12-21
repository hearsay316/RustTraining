#!/usr/bin/env bash
# Publish the packaged books (dist/*.epub, dist/*.pdf) as a versioned release.
#
# Every run makes a release of its own — v1, v2, … — like any versioned
# project: earlier versions stay downloadable on the Releases page, and the
# newest one is marked "Latest". Readers get the newest build from
#   https://github.com/<owner>/<repo>/releases/latest/download/<slug>[-zh].pdf
#
# A run is safe to repeat: a commit that already has a version gets that
# release refreshed instead of a second one.
#
# Versions are read from the tags of the checkout, so it has to carry the
# whole history (fetch-depth: 0).
#
# The workflow token may only publish for the commit that was built: GitHub
# refuses to let it create a tag or a release for an older commit when the
# workflow files differ ("Resource not accessible by integration"). A release
# for an older commit, such as the version 1 that replaced the old
# "books-latest" release, is therefore renamed by a person beforehand; the
# script stops while that release still exists.
#
# Needs gh (a GitHub runner has it) and these variables:
#   GH_TOKEN         token with permission to create releases
#   GH_REPOSITORY    <owner>/<repo>
#   GH_SHA           the commit that was built
#   GH_SERVER_URL    optional, https://github.com by default
#
# -x makes the CI log name the command that failed.
set -euxo pipefail

: "${GH_TOKEN:?GH_TOKEN is required}"
: "${GH_REPOSITORY:?GH_REPOSITORY is required}"
: "${GH_SHA:?GH_SHA is required}"
server="${GH_SERVER_URL:-https://github.com}"

# The commit a tag points at, or nothing when there is no such tag.
tag_sha() { git rev-parse -q --verify "refs/tags/$1^{commit}" 2>/dev/null || true; }

# The numbers of the versions that exist as tags, lowest first.
version_numbers() {
  git tag --list 'v[0-9]*' | sed -n 's/^v\([0-9]\{1,\}\)$/\1/p' | sort -n
}

has_release() { gh release view "$1" >/dev/null 2>&1; }

# The version tag that points at the given commit, if there is one.
tag_of() {
  local n
  for n in $(version_numbers); do
    if [ "$(tag_sha "v$n")" = "$1" ]; then
      echo "v$n"
      return 0
    fi
  done
  return 1
}

# The version that was published from the given commit, if any.
released_version_of() {
  local tag
  tag="$(tag_of "$1" || true)"
  [ -n "$tag" ] && has_release "$tag" || return 1
  echo "$tag"
}

# Release notes, with the commits made since the previous version.
write_notes() {
  local base="$server/$GH_REPOSITORY/releases/download/$tag"
  {
    echo "- 版本：\`$version\`"
    echo "- 构建时间：\`$(date -u '+%Y-%m-%d %H:%M UTC')\`"
    echo "- 对应提交：\`$GH_SHA\`"
    if [ -n "$previous" ]; then
      echo
      echo "相对上一版（$previous）的改动："
      echo
      git log --no-merges --format='- `%h` %s' "$previous_commit..$GH_SHA" | head -20
    fi
    echo
    echo "中文版的文件名带 \`-zh\`，例如 \`async-book-zh.pdf\`。全部版本都在 [Releases]($server/$GH_REPOSITORY/releases) 页面。"
    echo
    echo "| 文件 | 大小 |"
    echo "|---|---|"
    local file name mb
    for file in dist/*.epub dist/*.pdf; do
      name="$(basename "$file")"
      mb=$(( ($(stat -c %s "$file") + 999999) / 1000000 ))
      echo "| [$name]($base/$name) | ${mb} MB |"
    done
  }
}

# 1. Versioning started on top of a rolling "books-latest" release. A person
#    renames that release to its version tag; until then nothing is published.
if gh release view books-latest >/dev/null 2>&1; then
  echo "::error::The release \"books-latest\" still exists. Rename it to its version tag first (on GitHub: edit the release, set the tag and the title to v1), then run the workflow again."
  exit 1
fi

# 2. This build: the version it already has (a repeated run), or the next one.
last="$(version_numbers | tail -1)"
next=$(( ${last:-0} + 1 ))
tag="$(released_version_of "$GH_SHA" || true)"
if [ -z "$tag" ]; then
  tag="v$next"
  echo "publishing $tag"
else
  echo "this commit already is $tag; refreshing it"
fi
version="$tag"
previous="v$(( ${tag#v} - 1 ))"
previous_commit="$(tag_sha "$previous")"
if [ -z "$previous_commit" ]; then
  previous=""
fi

# 3. The release. A new version becomes the "Latest" one; refreshing an older
#    version leaves "Latest" where it is.
write_notes > notes.md
if has_release "$tag"; then
  gh release edit "$tag" --notes-file notes.md
  gh release upload "$tag" dist/*.epub dist/*.pdf --clobber
else
  gh release create "$tag" --target "$GH_SHA" --latest \
    --notes-file notes.md dist/*.epub dist/*.pdf
fi
echo "$tag is published"
