#!/usr/bin/env bash
# The macOS half of a release, once the Release workflow has published the tag: builds the app and the CLI for Apple silicon and Intel from the
# tag, packs "GPUI Stack.app" per architecture (signed ad hoc), uploads GPUI-Stack-<version>-macos-<arch>.zip and its
# .sha256 to the release, adds the macOS rows to the release notes and pushes the filled cask to
# <owner>/homebrew-tap (the repository's owner; make that repository once, empty, before the first release).
#   tools/macos-release.sh v1.2.3
# Release extras' macos job runs it on GitHub's macos-15 runner; by hand on a Mac it is the fallback. Needs: rustup,
# gh (signed in, write access here) and push access to the tap: with TAP_DEPLOY_KEY set (CI's secret, the private half
# of homebrew-tap's write deploy key: SETUP.md, Releases), else git's own SSH access. Builds in a clean worktree of
# the tag under target/macos-release/, so the checkout it runs from is left alone.
set -euo pipefail
tag=${1:?usage: tools/macos-release.sh v1.2.3}
[[ $tag =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "macos-release: '$tag' isn't a release tag" >&2; exit 2; }
[ "$(uname -s)" = Darwin ] || { echo "macos-release: run it on a Mac" >&2; exit 2; }
version=${tag#v}
cd "$(dirname "$0")/.."
root=$PWD
# this checkout's GitHub repository, and its owner's tap: never another owner's
repo=$(gh repo view --json nameWithOwner --jq .nameWithOwner)
owner=${repo%%/*}
tap=$owner/homebrew-tap
brew_tap=$(printf '%s' "$owner" | tr '[:upper:]' '[:lower:]')/tap
name='GPUI Stack'
file=GPUI-Stack
work=$root/target/macos-release/$tag
rm -rf "$work"
# a worktree left by an earlier run that stopped half way would refuse the add below
git worktree prune
mkdir -p "$work/out"
git fetch -q origin "refs/tags/$tag:refs/tags/$tag"
git worktree add -q --detach "$work/src" "$tag"
trap 'git -C "$root" worktree remove --force "$work/src" 2>/dev/null || true' EXIT

# the Rust mise.toml pins, both targets
rust=$(sed -n 's/^rust = { version = "\([^"]*\)".*/\1/p' "$work/src/mise.toml")
rustup toolchain install "$rust" --profile minimal --no-self-update \
  --target aarch64-apple-darwin --target x86_64-apple-darwin
export RUSTUP_TOOLCHAIN=$rust
# the commit Settings › About shows
GPUI_STACK_BUILD_COMMIT=$(git rev-parse "$tag^{commit}")
export GPUI_STACK_BUILD_COMMIT

# Not --locked, like dist's Linux build: every dependency stays as Cargo.lock pins it, but a lock whose workspace
# crates lag the tag's version (release-please's jsonpath missing a crate) is brought up to date in place instead of
# stopping the build. A [[bin]] with required-features needs `--features` here too: cargo skips it silently.
for arch in aarch64 x86_64; do
  (cd "$work/src" && cargo build --release --target "$arch-apple-darwin" -p gpui-stack-app -p gpui-stack-cli --bins)
done

# the .app per architecture: the bundle `gpui-stack --install-app` writes (by this Mac's own build), each
# architecture's two binaries put in, then signed ad hoc again, the CLI first (nested code)
host=$(uname -m | sed 's/arm64/aarch64/')
for arch in aarch64 x86_64; do
  bins=$work/src/target/$arch-apple-darwin/release
  "$work/src/target/$host-apple-darwin/release/gpui-stack" --install-app --to "$work/out/$arch"
  app="$work/out/$arch/$name.app"
  install -m 755 "$bins/gpui-stack" "$bins/gpui-stack-cli" "$app/Contents/MacOS/"
  codesign --force --sign - "$app/Contents/MacOS/gpui-stack-cli"
  codesign --force --sign - "$app"
  codesign --verify --strict --deep "$app"
  lipo -archs "$app/Contents/MacOS/gpui-stack" | grep -qx "${arch/aarch64/arm64}"
  zip=$file-$version-macos-$arch.zip
  ditto -c -k --keepParent "$app" "$work/out/$zip"
  (cd "$work/out" && shasum -a 256 "$zip" >"$zip.sha256")
done
gh release upload "$tag" --repo "$repo" --clobber "$work"/out/"$file"-*-macos-*.zip*

# the release notes: the macOS rows above the Linux one, once
notes=$(gh release view "$tag" --repo "$repo" --json body --jq .body)
if ! grep -q "macos-aarch64.zip" <<<"$notes"; then
  url="https://github.com/$repo/releases/download/$tag"
  rows="| macOS, Apple silicon | \`brew install --cask $brew_tap/gpui-stack\`, or [$file-$version-macos-aarch64.zip]($url/$file-$version-macos-aarch64.zip) |
| macOS, Intel | \`brew install --cask $brew_tap/gpui-stack\`, or [$file-$version-macos-x86_64.zip]($url/$file-$version-macos-x86_64.zip) |"
  mac="The macOS app isn't signed by an Apple Developer ID: the first time, click Open Anyway in System Settings › Privacy & Security, or run \`xattr -dr com.apple.quarantine \"/Applications/$name.app\"\`."
  # through the environment: macOS's awk refuses a newline in a -v value
  ROWS=$rows MAC=$mac awk '
    /^Every file has/ && !said { print ENVIRON["MAC"] " " $0; said = 1; next }
    { print }
    /^\| --- \| --- \|$/ && !done { print ENVIRON["ROWS"]; done = 1 }
  ' <<<"$notes" >"$work/notes.md"
  gh release edit "$tag" --repo "$repo" --notes-file "$work/notes.md"
fi

# the cask, from this checkout's template (packaging, not the build: a fix to it reaches an existing tag)
sha() { cut -d' ' -f1 "$work/out/$file-$version-macos-$1.zip.sha256"; }
if [ -n "${TAP_DEPLOY_KEY:-}" ]; then
  # CI: the tap's write deploy key, in a 0600 file only for this push, and only GitHub's published ed25519 host key
  # (docs.github.com, "GitHub's SSH key fingerprints") trusted
  sshdir=$(mktemp -d)
  trap 'rm -rf "$sshdir"; git -C "$root" worktree remove --force "$work/src" 2>/dev/null || true' EXIT
  (umask 077 && printf '%s\n' "$TAP_DEPLOY_KEY" >"$sshdir/key")
  echo "github.com ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl" >"$sshdir/known_hosts"
  export GIT_SSH_COMMAND="ssh -i $sshdir/key -o IdentitiesOnly=yes -o StrictHostKeyChecking=yes -o UserKnownHostsFile=$sshdir/known_hosts"
elif [ "${GITHUB_ACTIONS:-}" = true ]; then
  echo "macos-release: the zips and notes are on the release, but the cask can't be pushed: no TAP_DEPLOY_KEY secret." >&2
  echo "Add the private half of $tap's write deploy key (SETUP.md, Releases):" >&2
  echo "  gh secret set TAP_DEPLOY_KEY -R $repo < <key file>" >&2
  echo "then run Release extras again with $tag." >&2
  exit 1
fi
git clone -q "git@github.com:$tap.git" "$work/tap"
if ! git -C "$work/tap" config user.email >/dev/null; then # a fresh runner has no identity
  git -C "$work/tap" config user.name "github-actions[bot]"
  git -C "$work/tap" config user.email "41898282+github-actions[bot]@users.noreply.github.com"
fi
mkdir -p "$work/tap/Casks"
sed -e '/^#/d' -e "s/@VERSION@/$version/" -e "s/@SHA256_AARCH64@/$(sha aarch64)/" -e "s/@SHA256_X86_64@/$(sha x86_64)/" \
  -e "s#github.com/TerrorSquad/gpui-stack#github.com/$repo#g" \
  "$root/packaging/homebrew/gpui-stack.rb.in" >"$work/tap/Casks/gpui-stack.rb"
if grep -n '@[A-Z0-9_]*@' "$work/tap/Casks/gpui-stack.rb"; then echo "macos-release: an unfilled placeholder" >&2; exit 1; fi
cd "$work/tap"
git add Casks/gpui-stack.rb
if git diff --cached --quiet; then
  echo "macos-release: the cask is already $version"
else
  git commit -q -m "gpui-stack $version"
  git push -q
fi
echo "macos-release: $tag's macOS zips are on the release and $brew_tap/gpui-stack is $version"
