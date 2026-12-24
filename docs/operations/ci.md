# CI

`.github/workflows/ci.yml` runs `cargo xtask verify` on macOS, Windows and Linux for every pull request and every push to `master`: format, the comment check, clippy with warnings as errors, and the tests. The three jobs run to the end even when one fails, so a platform-specific break shows on its own.

The `CI OK` job fails when any of them failed or was cancelled, so a branch rule can require that one job instead of each platform.

`.github/workflows/release.yml` runs on a `v*` tag: it builds, signs and notarizes the macOS disk image and publishes the GitHub Release ([Release](release.md)).

`.github/workflows/pr-title.yml` checks that a pull request title is a Conventional Commit subject.

CI has no keyboard: everything it tests runs against the recorded replies.
