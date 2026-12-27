# Development

## Rules

- A press decides the result at once. The animation only hides it: grey
  values over **Rolling…**, **Flipping…** or **Picking…** are not results and
  take no random numbers.
- Pressing again during an animation replaces the hidden result and starts
  the animation over. Editing the settings or showing the key anew clears it.
- The largest possible total (`dice × sides + modifier`) is 9999, so every
  result stays readable.
- **NAT 20** and **NAT 1** are for exactly one 20-sided die, before the
  modifier. The large number includes the modifier.
- **Fix** names the setting to correct; pressing alerts without a result.
- Keys have no background: the wallpaper stays visible.

Results use `rand` with the system's entropy. The plugin uses no network,
files or accounts, and keeps results only in memory.

## Build and test

```sh
cargo test --locked
```

Save every look of the keys, at the 72 × 72 pixels of a Stream Deck MK.2, on
a dark and a bright wallpaper:

```sh
DICE_PREVIEW=target/preview.png cargo test pictures
```

`src/font.ttf` holds the printable ASCII characters and `…` of Noto Sans
Bold. The keys are drawn from its outlines, so they look the same on every
system.

## Pictures

```sh
deckly-cli screenshot
```

Makes the pictures in `marketplace/media/` from `marketplace/pictures.json`,
with the keys of the running plugin. It rolls until a natural 20 comes up, so
it takes about half a minute.
