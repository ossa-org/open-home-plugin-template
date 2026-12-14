# Open Lamps

A plugin of [Open Home](https://github.com/ossa-org/open-home). What a plugin can do is in the [Open Home SDK](https://github.com/ossa-org/open-home-sdk).

## Map

| Path | What | Stack |
| --- | --- | --- |
| `src/lamps.rs` | The things, what they are asked, what is kept | Rust |
| `src/view.rs` | What the page asks, and who may | Rust |
| `web` | The page, its icon and its languages | JavaScript |
| `tests` | The plugin next to a portal that only exists in the test | Rust |

## Commands

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
docker buildx build --output type=local,dest=package .
```

## Rules

**Check who asks.** Every route of the view takes a `Person` and asks `may`. The portal checks actions by itself, but not the requests of your page.

**Tell the home about every change.** Whoever made it, `home.set` follows, and the page hears of it on `api/changes`.

**Keep addresses relative.** The path of the page changes, and it has no cookies and no `localStorage`.

**Write titles in English.** A file in `web/languages` holds the words of each other language, with the English text as the key. The portal reads the same file.

**Name the same version in `Cargo.toml` and `open-home.json`.** A test compares them, and the release compares the tag.

**Keep a secret of a device out of logs and errors.** Documents are in the backups of the portal, and nowhere else.

## Git

Commit only when the person asks. Use a conventional commit subject.
