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
# The first run after this scheme started keeps the build that the old
# "books-latest" release held: its files are downloaded and published again
# under a version tag. GitHub refuses to let the workflow token create a tag
# on an older commit (it says the App may not update workflow files), so that
# tag has to be pushed by a person beforehand; the script says so and stops
# before deleting anything when it is missing.
#
# Versions are read from the tags of the checkout, so it has to carry the
# whole history (fetch-depth: 0).
#
# Needs gh (a GitHub runner has it) and these variables:
#   GH_TOKEN         token with permission to create releases on the newest commit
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

# Release notes. $1 is "version" (lists the commits made since the previous
# one), "kept" (the build archived from "books-latest"; it lists no files,
# because dist/ holds the new build) or nothing; $2 is the commit built.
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

# 1. Keep the build that the old "books-latest" release holds, unless it is
#    this very commit or was already published as a version.
last="$(version_numbers | tail -1)"
next=$(( ${last:-0} + 1 ))
latest_sha="$(tag_sha books-latest)"
if [ -n "$latest_sha" ] && [ "$latest_sha" != "$GH_SHA" ]; then
  old="$(tag_of "$latest_sha" || true)"
  if [ -z "$old" ] || ! has_release "$old"; then
    tag="${old:-v$next}"
    version="$tag"
    write_notes kept "$latest_sha" > notes-kept.md
    rm -rf old
    mkdir old
    gh release download books-latest --dir old
    if ! gh release create "$tag" --target "$latest_sha" --title "$tag" \
      --notes-file notes-kept.md old/*; then
      echo "::error::GitHub refused to publish $tag for commit $latest_sha. Push the tag yourself (git tag $tag $latest_sha && git push origin $tag), then run the workflow again. Nothing was deleted."
      exit 1
    fi
    gh release delete books-latest --yes --cleanup-tag
    echo "kept the previous build as $tag"
    next=$(( ${tag#v} + 1 ))
  fi
fi

# 2. This build: the version it already has (a repeated run), or the next one.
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
write_notes version "$GH_SHA" > notes.md
if has_release "$tag"; then
  gh release edit "$tag" --notes-file notes.md
  gh release upload "$tag" dist/*.epub dist/*.pdf --clobber
else
  gh release create "$tag" --target "$GH_SHA" --latest \
    --notes-file notes.md dist/*.epub dist/*.pdf
fi
echo "$tag is published"
