# CLAUDE.md

Rules for Claude Code working in this repository. They supplement the
organisation's shared agent rules, which the session's environment attaches as
a private repository. If that repository is not attached, say so before the
first commit and stop until the user confirms.

## Non-negotiable rules

These hold whether or not the shared rules are loaded.

- Never commit to `main`. Branch from a freshly fetched `origin/main`.
- Never merge, approve or close a pull request: open it, return the URL, and
  recommend closure.
- Stop and report before any commit, amend or push, and wait for "go",
  "commit and push" or "commit and pr".
- Commits are signed as the agent's GitHub account, never as
  `noreply@anthropic.com`. Check `git var GIT_AUTHOR_IDENT` before the first
  commit.
- Report a security finding privately, never in a public issue, PR, comment, doc
  or commit message. Say nothing public about it, not even that one exists.
- Never print a token or key.

## Overview

**cull-gmail** culls email from a Gmail account through the Gmail API: it
authenticates with OAuth2, queries and filters messages by retention rules, and
trashes or deletes them in batches. It ships one crate, `cull-gmail` (library
`cull_gmail` and the `cull-gmail` binary), to crates.io.

## Architecture

```
crates/cull-gmail/
├── src/
│   ├── lib.rs               # library entry; crate docs come from docs/lib/lib.md
│   ├── cli/                 # the binary: main.rs and one module per subcommand
│   ├── gmail_client.rs, gmail_client/   # API client, OAuth2, token persistence
│   ├── client_config.rs, client_config/ # configuration
│   ├── message_list.rs, rules.rs, rules/, retention.rs, retention/,
│   │   rule_processor.rs, eol_action.rs   # querying and retention rules
│   └── error.rs, utils.rs, test_utils.rs
├── tests/                   # CLI and client tests; two integration tests are ignored
├── docs/lib/                # sources for the crate-level docs
└── release.toml, release-hook.sh
docs/                        # sources the crate and root READMEs are built from
```

- `deny.toml` (workspace root) is the single source of truth for advisory
  ignores and license policy. `.cargo/audit.toml` is derived from it by
  `jci-audit sync`: never edit it by hand.
- `pcu.toml` holds the `verify-signatures` policy. It is read from `main`, never
  from the branch under review. Only GitHub App bot addresses go in its allow
  list; people are trusted by being collaborators with write access.
- `PRLOG.md` and `crates/cull-gmail/CHANGELOG.md` are generated: do not edit
  them. Both READMEs are rebuilt at release from `docs/`: edit the sources.

## Development commands

```bash
cargo fmt --all -- --check                              # rustfmt.toml: max_width 100
cargo clippy --all --tests --all-features -- -D warnings
cargo nextest run --workspace --all-features --profile ci
cargo test --doc
cargo audit -D warnings                                 # reads .cargo/audit.toml
cargo msrv verify                                       # workstation tool
```

Run the nightly format (`rustfmt-nightly.toml`) first and revert drift onto
unrelated files. The Gmail integration tests are `#[ignore]`d because they need
real OAuth2 credentials and a test account: do not run them without the user.

## Repository-specific rules

- Edition 2024. `rust-version` is 1.88: keep it in step with the
  `min_rust_version` pipeline parameter in `.circleci/config.yml`.
- Tag prefix: crate `cull-gmail-v<VERSION>`. `release.toml` consolidates the
  release commits and signs the commit and tag.
- A release rewrites the `cull-gmail = "x.y.z"` text in `docs/lib.md`, which
  feeds both READMEs: do not edit those version strings by hand.
- `chrono` and `google-apis-common` are unmaintained and arrive through
  `google-gmail1`, the only Rust Gmail client. Their advisories are ignored in
  `deny.toml`; the same ids are repeated in the `ignore_advisories` parameter of
  the two `toolkit/security` jobs in `.circleci/config.yml`: change all of them
  together.

## CI/CD

CircleCI, 3-file model (`.circleci/{config.yml,release.yml,update_prlog.yml}`)
on `jerus-org/circleci-toolkit` (version pinned in those files, bumped by
Renovate). Release calculates versions before an approval gate, then
`toolkit/release_crate` and `toolkit/release_prlog`. A pull request runs
`verify_commit_signatures`, which reads `pcu.toml` from `main`, the required and
optional builds, the common tests, the doc build, idiomatic Rust (fmt and
clippy) and the security audit.
