# Dice for Deckly

**Community · Fun · 0.0.1** — `com.auuruum.dice` is a personal plugin by
auuruum, who also maintains Deckly. It is not a first-party Deckly plugin.
The Rust code and original SVG artwork are [MIT licensed](LICENSE).

## Roll Dice

Assign **Fun → Roll Dice** to a key and press it for a total.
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
unmodified roll. The large number always includes the modifier.

## Coin Flip

Assign **Fun → Coin Flip** and press it for **Heads** or **Tails**.

## Random Number

Assign **Fun → Random Number** and press it for a whole number between:

- **Minimum:** −99999 to 99999 (default 1).
- **Maximum:** −99999 to 99999 (default 100).

Both ends can come up. **Fix** with **Min > Max** means the range is upside
down; pressing alerts without picking.

## Animation

Every action has the same two settings:

- **Animate the result:** on by default. Turn it off to show results at once.
- **Duration (ms):** 100–2000 (default 500).

The press decides the result; the animation only hides it. Greyed values
over **Rolling…**, **Flipping…** or **Picking…** are not results and use no
random numbers, so the outcome is the same without them. Pressing again
during an animation replaces the hidden result with a new one and starts the
animation over. With the animation off, a result equal to the last one
leaves the key looking the same.

Editing the settings or showing the key anew stops the animation and clears
the result.

## Access and testing

All results use `rand` locally with system entropy. No network, accounts, files,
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

To look at the faces without Deckly, draw them into `target/preview.png` at
72 × 72 pixels each, and four times larger into `target/preview-large.png`:

```sh
cargo test --locked preview -- --ignored
```

The faces are the plugin's own. The drawing only follows Deckly's layout and
default font, so it is an approximation, not a photo of a device.
