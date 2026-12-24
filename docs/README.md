# Documentation

Find what you need by who you are.

## I use Eclipse

- [Using Eclipse](user/eclipse.md): remap keys, the Mac layout, profiles for each computer, lighting, and the live test

## I build or run it

The [README](../README.md) has the quickstart. The runbooks:

- [Development](operations/development.md): toolchain, running the app, pictures of the UI without a keyboard, reading a keyboard, Git hooks
- [CI](operations/ci.md): what runs on every push
- [Release](operations/release.md): cutting a version, signing and notarizing, the credentials it needs

## I work on this repository

Start with [AGENTS.md](../AGENTS.md) for the commands, where code goes and the stop rules, and [CODING_STANDARDS.md](../CODING_STANDARDS.md) for where each coding rule lives.

Then the [Context Map](../CONTEXT-MAP.md) and the one context it names:

- [Keyboard glossary](internals/keyboard/GLOSSARY.md), the [protocol notes](internals/keyboard/protocol.md) and the [Keyboard ADRs](internals/keyboard/adr)
- [System-wide ADRs](internals/system/adr): Rust and Rune, comments, updates, commands
- [ADR template](internals/adr-template.md)

## I am an agent

[AGENTS.md](../AGENTS.md) is the law. Skills live in [`.agents/skills/`](../.agents/skills); `.claude/skills/` links to the same folders.

## Where a sentence belongs

Every piece of knowledge has one home, and every other mention links to it. If the home already says it, link; if it says it differently, fix the home.

| Kind of knowledge | Home |
| --- | --- |
| What a term means | [`internals/keyboard/GLOSSARY.md`](internals/keyboard/GLOSSARY.md) |
| Which contexts exist | [`CONTEXT-MAP.md`](../CONTEXT-MAP.md) |
| Protocol facts the code cannot show | [`internals/keyboard/protocol.md`](internals/keyboard/protocol.md) |
| Why a decision was made and what it cost | an ADR in `internals/keyboard/adr/` or `internals/system/adr/` |
| Commands, where code goes, what to ask first | [`AGENTS.md`](../AGENTS.md) |
| How a user does something | [`user/eclipse.md`](user/eclipse.md) |
| How to build, run and check it | `operations/`; the [README](../README.md) keeps the quickstart |
| A workaround for a defect in software we do not own | a `VENDOR:` comment at the workaround |
| What the code does, and what a test proves | the code: its names, types and tests |
| Why a change was made | the commit message |

## Writing user docs

A page in `user/` helps someone use the panel, not build it. Name the tab and the button the reader needs, say what is stored on the keyboard and what on the computer, and call out anything that cannot be undone. Leave out code and contributor commands.
