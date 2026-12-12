# Contributing to GPUI Stack

Thank you for helping. This page is for people; [CLAUDE.md](CLAUDE.md) is the longer guide written for coding
agents, and it holds every rule in detail. Where the two seem to disagree, ask in the pull request.

## Building

- Install [mise](https://mise.jdx.dev) and run `mise install` in the repository: it installs the pinned Rust
  toolchain and every dev tool (`mise.toml`).
- On Debian or Ubuntu: `sudo apt install libfontconfig-dev libxkbcommon-x11-dev libxcb1-dev libx11-xcb-dev
  libwayland-dev libvulkan-dev` (and `mesa-vulkan-drivers` if the machine has no Vulkan driver).
- `mise run app` opens the window (release build); `mise run dev -- ls` runs `gpui-stack-cli`.

## Checking your change

- `mise run check` before every commit: formatting, `typos`, a secret scan (gitleaks), clippy with warnings as
  errors, unused and denied dependencies, and every test. It must be green.
- `mise run quick` while you iterate: only the crates you changed and those depending on them.
- `mise run screens` checks the approved screenshots in a Linux container (`-- update` approves new ones).
- Integration tests are one binary per crate, `tests/it.rs`: a new test file is a `mod` there, never a new binary.

## Rules a change keeps

- **Commits** follow [Conventional Commits](https://www.conventionalcommits.org/) (`feat(core): …`, `fix(app): …`).
- **Significant decisions** are recorded as an ADR in [docs/adr/](docs/adr/README.md).
- **Every behaviour gets a test.** Comments say why, in plain English.
- **Every visible change** updates its guide page in `docs/guide/` (then `mise run site`); the changelog is What's
  new.
- **Every user action** is a row in the action registry (`crates/app/src/actions.rs`), and every change goes through
  one `Edit` with its undo.
- **Dependencies** must be under a licence on `deny.toml`'s list (checked by `cargo deny` in `mise run check`).
- **No secrets or personal paths** in code, tests, docs or commit messages: test addresses use `example.org`.

## Releases

Every workflow starts only by hand. Run **Release Please** (Actions), merge the pull request it opens, then run it
again: that run tags the version and starts `release.yml`, in which [dist](https://opensource.axo.dev/cargo-dist/)
builds the Linux archives with their sums, the SBOM and attestations. Then run **Release extras** with the tag: it
adds the AppImage and the release notes. The macOS app is built on a Mac: `tools/macos-release.sh <tag>` uploads its
zips and pushes the cask to the Homebrew tap. `release.yml` is generated from `dist-workspace.toml`: run
`dist generate` after changing it (`mise run check` fails when they disagree).

## AI-assisted contributions

Allowed. You answer for every line you submit as if you had typed it: read it, test it, and be ready to explain it.

## Licence

<!-- yours: your licence -->
GPUI Stack is under the MIT licence or the Apache License 2.0, at your option ([LICENSE-MIT](LICENSE-MIT),
[LICENSE-APACHE](LICENSE-APACHE)). By contributing you agree your contribution is under the same terms.

## Conduct and security

Everyone taking part follows the [code of conduct](CODE_OF_CONDUCT.md). Report a security problem privately as
[SECURITY.md](SECURITY.md) says, never in a public issue.
