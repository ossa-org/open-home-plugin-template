# Open Home plugin template

A plugin of [Open Home](https://github.com/ossa-org/open-home) to start yours from. It has two lamps that exist only here, a page to switch them, storage, tests, and a release for four kinds of machines.

## Start

1. Choose **Use this template** on GitHub, and clone your new repository.
2. Give it your name: `scripts/rename.sh "Open Fan"`.
3. Run `cargo test`.

You need [Rust](https://rustup.rs). [Docker](https://docs.docker.com/get-docker/) is only for the package. A plugin builds on Linux and macOS.

## What to change

| To | Change |
| --- | --- |
| reach a real device | `LAMPS` and `Lamps::write` in [`src/lamps.rs`](src/lamps.rs) |
| show other properties and actions | `describe` in the same file |
| change what the page can ask | [`src/view.rs`](src/view.rs) |
| change the page | [`web`](web), which is plain HTML without a build |
| add a language | a file in [`web/languages`](web/languages) |
| change the icon | [`web/icon.svg`](web/icon.svg), one shape on a transparent ground |

The portal gives you the sign-in, access, the dashboard, backups, logs and metrics. It draws the controls of a thing from its properties, so a plugin works without a page as well: leave `view` out of [`open-home.json`](open-home.json).

[Open Robot](https://github.com/ossa-org/open-robot) and [Open Hue](https://github.com/ossa-org/open-hue) are whole plugins for real devices. Open Robot is also a desktop app.

## Try it

Build the package and install it in the portal under **Settings → Plugins**, from the file:

```bash
docker buildx build --output type=local,dest=package .
```

It is built for the machine you are on. For another one add `--platform linux/amd64`, `linux/arm64`, `linux/arm/v7` or `linux/riscv64`.

## Release it

Put the same version in `Cargo.toml` and `open-home.json`, and push a tag such as `v0.1.0`. GitHub builds the packages and publishes them. From then on anybody can install the plugin by the address of your repository, and the portal offers the next versions by itself.

## Licence

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), as you choose.
