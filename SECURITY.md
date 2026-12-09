# Security policy

Thank you for taking the time to report a weakness in GPUI Stack.

## Reporting a weakness

Report it privately, never in a public issue, a discussion or a pull request:

- through GitHub's private vulnerability reporting (the **Report a vulnerability** button on the repository's
  **Security** tab), or
- by email to security@example.org.

Say what you found, how to reproduce it, and which version (Settings › About shows it). Leave out your notes and
anything else private: a report never needs them.

There is no PGP key for now. GitHub's private reporting is encrypted in transit and seen only by the maintainers.

## What happens next

- An acknowledgement within 7 days. That is a goal, not a promise.
- A fix, then disclosure once a release carries it. You are credited if you want to be.
- There is no bug bounty.

## Supported versions

Only the latest release gets security fixes.

## Scope

<!-- yours: what your app guards, and what it doesn't -->

In scope:

- the app and the `gpui-stack-cli` command-line tool;
- the `gpui-stack://` link handling and the single-instance socket (a link or a later launch never changes data by
  itself);
- the release files (the AppImage, the macOS zips, the Homebrew cask) as published on the Releases page.

Out of scope:

- an attacker who already controls your user account;
- builds not made from this repository's releases.
