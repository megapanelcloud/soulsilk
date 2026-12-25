# For developers

## How it works

| Module | Job |
|---|---|
| `logic/spawner` | The data of a spawner: what is kept in the item and written back |
| `logic/seal` | HMAC-SHA256 over that data with the key of the server |
| `logic/rules` | What happens to a broken spawner |
| `logic/explosion`, `logic/mob`, `logic/legacy` | Explosion tiers, mob names, items of SilkSpawners |
| `logic/toml_edit` | Changes switches in `config.toml` and keeps the comments |
| `events/breaking`, `events/placing`, `events/egg`, `events/explosion` | What players do |
| `items` | Builds and reads spawner items |
| `commands/` | `/soulsilk` |
| `storage` | The files the plugin writes: `secret.key` and the switches of `setup` |
| `config`, `messages`, `permissions`, `placeholders`, `feedback` | What their names say |

Everything in `logic` runs without a server; its unit tests run with `cargo test`.

How nothing gets doubled:

- The block break only notes what should happen. The item is made when the server reports the drops of the block,
  so a break that another plugin cancels gives nothing.
- A block is placed and its data written in the same callback, before the item is taken; there is never an
  empty spawner in between.
- A mined spawner leaves no experience.
- Block, inventory and dropped items are saved together by the server.

Nothing runs on a timer.

## Build

Rust 1.99 or later:

```sh
cargo build --release      # target/release/libsoulsilk.so
cargo test
cargo clippy --all-targets -- -D warnings
scripts/package.sh         # dist/soulsilk-<version>.soul for this platform
```

The package holds `THIRD_PARTY_LICENSES`; `scripts/third-party-licenses.py` writes it again after a change of
dependencies or toolchain.

A package can hold libraries for several platforms: build it on each and put the folders `native/<target>/` into
one archive. Only Linux on x86-64 has been tested.
