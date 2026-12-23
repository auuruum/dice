# Dice for Deckly

**Community · Fun · 0.0.1** — `com.auuruum.dice` is a personal plugin by
auuruum, who also maintains Deckly. It is not a first-party Deckly plugin.
The Rust code and original SVG artwork are [MIT licensed](LICENSE).

## Roll Dice

Assign **Fun → Roll Dice** to a key. Press it for an immediate total.
The default is one D20 with no modifier. Each key has its own settings:

- **Die:** D4, D6, D8, D10, D12, D20, D100 or Custom.
- **Custom sides:** 2–1000 (default 6).
- **Dice:** 1–100.
- **Modifier:** −999 to +999, applied once. For example, `3D6+2` with
  rolls of 2, 4 and 5 shows 13.

The largest possible total (`dice × sides + modifier`) must not exceed
9999 so every result fits in four characters. Zero and negative totals are
valid. **Fix** indicates invalid settings; pressing alerts without rolling.
**Max 9999** means to reduce the count, sides or modifier.

For exactly one 20-sided die, gold **NAT 20** and red **NAT 1** refer to the
unmodified roll. The large number always includes the modifier. Editing the
settings or showing the key anew clears the result.

## Access and testing

Rolls use `rand` locally with system entropy. No network, accounts, files,
desktop input or direct device access are needed. Deckly stores the key
settings; the plugin keeps results only in memory.

Build with Rust 1.95+ and the published `deckly-sdk` 0.0.2:

```sh
cargo build --locked
cargo test --locked
```

The SDK harness exercises the production random source and controlled rolls
without Deckly or hardware. On Linux with unprivileged user namespaces,
after caching dependencies, run the suite without network connectivity:

```sh
unshare -Urn cargo test --locked --offline
```
