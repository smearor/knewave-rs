# knewave-rs

[![GitHub](https://img.shields.io/badge/github-smearor%2Fknewave--rs-blue)](https://github.com/smearor/knewave-rs)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Fonts: OFL-1.1](https://img.shields.io/badge/fonts-OFL--1.1-orange)](crates/knewave/assets/FONT-LICENSE.txt)

The [Knewave](https://www.theleagueofmoveabletype.com/knewave) typeface by Tyler Finck ([The League of Moveable Type](https://www.theleagueofmoveabletype.com/)) as Rust embedded-font constants - a bold brush-marker display face for scores, badges and headlines.

## Usage

```toml
[dependencies]
knewave = { git = "https://github.com/smearor/knewave-rs", features = ["all"] }
```

```rust
// install both cuts into fontconfig's per-app font dir
knewave::KNEWAVE.install_app("my-app");

// or single variants into a directory of your choice
knewave::KNEWAVE_REGULAR.install(dir);
```

Each variant is an [`EmbeddedFont`](https://github.com/smearor/smearor-commons) constant behind its own feature flag, so the binary only carries the cuts it uses. `KNEWAVE` is the [`EmbeddedFonts`] set of all variants (feature `all`).

| Feature | Constant | File |
|---|---|---|
| `regular` | `KNEWAVE_REGULAR` | `knewave.otf` |
| `outline` | `KNEWAVE_OUTLINE` | `knewave-outline.otf` |

## Font License

The font files in `crates/knewave/assets/` are licensed under the [SIL Open Font License 1.1](crates/knewave/assets/FONT-LICENSE.txt) (c) 2010 Tyler Finck, Reserved Font Name "Knewave".

## Crate License

The crate source is licensed under [MIT](LICENSE).
