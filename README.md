[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![release](https://img.shields.io/github/v/tag/Remade-With-Rust/freehold-light)](https://github.com/Remade-With-Rust/freehold-light/tags)
[![pure Rust](https://img.shields.io/badge/pure-Rust-b7410e.svg)](#release-status)
[![remade with rust](https://img.shields.io/badge/remade--with--rust-portfolio-orange.svg)](https://github.com/remade-with-rust)

### In The Wild
> [MATA Network](https://mata.network) ships Freehold Light as part of its default creative toolkit, providing sovereign resources in a distributed cloud.

Freehold tools run locally and keep files on the user's machine: no account and no upload. Freehold Light runs as a desktop app, and an agent can drive it over its CLI and its MCP server.

MATA builds Freehold into its tooling. **Download:** Windows and Apple silicon Mac builds, with SHA-256 checksums, are on [mata.network/freehold/light/](https://mata.network/freehold/light/) and on this repo's [Releases](https://github.com/Remade-With-Rust/freehold-light/releases) page.

# Freehold Light

## Photo library, RAW develop and grading.

Freehold Light is a photo library and RAW developer: catalogue and albums, RAW and DNG develop, curves, denoise, crop and faces. It is written in pure Rust. Light has no document file: a library is a folder whose catalogue is saved as each command happens, and edits can also be written to XMP sidecars beside the photos. Its own presets save as `.free-light-*` files. It exports JPEG, TIFF and PDF.

## On Remade With Rust crates

Round -2 moved every JPEG decode in Light to `rusty_jpeg` 0.4.14. Each row was gated with Light's own decode calls, old build against new, on 2,423 JPEGs (photographs, CMYK, progressive, 12-bit and damaged copies), 660 lossless JPEGs made with Light's LJ92 encoder, and 145 Light-written DNGs. **The losses are in the table too.**

| component | replaced | gated on | result | trade-off |
|---|---|---|---|---|
| `rusty_jpeg` 0.4.14 | jpeg-decoder 0.3.2 (thumbnails, previews, import probe, CMYK/YCCK, over 8 bits, all lossless) | the gate above | nothing lost on these paths; every clean JPEG byte-identical; 12-bit DCT JPEGs now open. Lossless JPEGs with whole-row restart intervals (the DNG layout): jpeg-decoder decoded all 165 wrongly, rusty_jpeg decodes them exactly | lossless files whose restart interval is not a whole row (37 samples): both decoders disagree with Light's own, and libjpeg-turbo refuses such files. Arithmetic coding and two-component frames stay refused |
| `rusty_jpeg` 0.4.14 | zune-jpeg (full-size 8-bit decode, preview cache, lossy DNG tiles) | the gate above | clean JPEGs within 3 levels of libjpeg-turbo, where zune-jpeg was up to 115 levels off on small files; damaged files still recover | **157 files cut right after a scan header no longer open** (zune-jpeg showed a 2-3 colour block; libjpeg-turbo refuses them too). **2 bit-flipped files with a bad spectral selection now fail**, though libjpeg-turbo reads them; synthetic damage, so no fallback was kept. Lossy DNG tiles move by ±1 8-bit code |

Left as it was: DNG lossless tiles (12, 14 and 16-bit) stay on Light's own LJ92 decoder. zune-jpeg stays only as a test oracle and through the `image` and `tiff` crates; Light's own code no longer decodes JPEG through it.

## Release status

- **Alpha:** expect rough edges and keep copies of important files. Release builds are not code-signed yet, so Windows SmartScreen and macOS Gatekeeper warn on first launch.
- **Permissive licence:** MIT OR Apache-2.0, except `crates/segment` (a port of the SAM 3 model code from Hugging Face Transformers), which is Apache-2.0 only.
- **Pure Rust:** the app, its CLI and every house crate in the table are written in Rust.
- **Signed releases:** every release is a signed `freehold-light-*` tag. This one is `freehold-light-v0.20.0-2`.
- **Built and tested:** `build-freehold -Test` on the tag's commit 6,303 passed, 3 failed, 59 ignored. Two of the failures are the GPU out-of-memory test and its child, which fail the same way on the previous release on the build machine; the third expects a folder that now exists on that machine. The Rust 1.95 check of the changed crates and the wasm32 check of `lightcraft-web` pass.
- **Binary scan:** `scan-binary` found no third-party brand names or links in either program.
- **Supply chain:** `cargo audit` on round -1: 0 vulnerabilities, 1 allowed warning (tokio RUSTSEC-2026-0386, `AsyncFd` on Unix, reached only through wasm-bindgen-futures). `cargo deny` advisories, licences and sources: ok.
- **Gated before it moved:** before each crate move, the old build and the new one ran side by side on the same files. Anything the new crate lost is in the table above, with the fallback that was kept or the reason none was.

## Drive it from an agent

Every Freehold CLI has the same shape:

```sh
freehold-light-cli commands [FILTER]            # every command, its id and its parameters
freehold-light-cli describe <command-id>        # one command's full parameter schema
freehold-light-cli run --in <file> --cmd '<command-id>={...}'
freehold-light-cli script steps.jsonl --in <file> --save <file>
freehold-light-cli mcp                          # MCP server on stdio, headless
```

Commands are the API: the menu items are thin wrappers over the same command ids. Read `commands` first rather than guessing ids. A headless session's work is lost when the process exits unless you save.

The app works on a library folder; `--library DIR` names one.

**MCP.** `freehold-light-cli mcp` serves Light's commands on stdio, headless by default. With `--connect` it talks to the running app instead, so a person watches the change. The app's control channel is off unless it is started with `--control PORT`, and every connection needs the token the app writes to `%USERPROFILE%\.freehold-light\control-<port>.token`. The server is named `freehold-light` and its resources are `freehold-light://…`. Check `freehold-light-cli mcp --help` for any file-access roots.

## Build from a tag

Build from the latest `freehold-*` tag. Its `Cargo.toml` takes the craft-libs crates from folders beside it (the `[patch."https://github.com/storytold/craft-libs"]` section, and `[patch.crates-io]` for vendored crates): `../craft-libs` (tag `freehold-craft-libs-c5a1cbf-3`) and `../craft-libs-1b34eba` (tag `freehold-craft-libs-1b34eba-1`). Each is a tag of [freehold-craft-libs](https://github.com/Remade-With-Rust/freehold-craft-libs); check them out beside the tool before you build.

```sh
git clone https://github.com/Remade-With-Rust/freehold-light
git -C freehold-light checkout freehold-light-v0.20.0-2
git clone https://github.com/Remade-With-Rust/freehold-craft-libs craft-libs
git -C craft-libs checkout freehold-craft-libs-c5a1cbf-3
git clone https://github.com/Remade-With-Rust/freehold-craft-libs craft-libs-1b34eba
git -C craft-libs-1b34eba checkout freehold-craft-libs-1b34eba-1
cd freehold-light
cargo build --release --locked
```

Official releases also set the optional `CRAFT_FONTS_DIR` build input to a craft-fonts checkout; NOTICE lists the fonts that embeds. LICENSE-MIT, LICENSE-APACHE and NOTICE are on the tag.

## The Remade With Rust ecosystem

<!-- ORG BOILERPLATE — keep identical across repos -->

**Remade With Rust** is an initiative by **[Mata Network](https://www.mata.network/)**
to rebuild essential C and C++ tools in Rust — for the memory safety, the
predictable performance, and the freedom of a permissive license. Each project
keeps the wire protocols and file formats people already use, in Rust code
you can depend on.

We build the core in the open, test it against real files, and open-source it
so the community can extend it. No copyleft. No surprises. Just the tools we rely on, made faster and
safer.

| Project | What it is |
|---|---|
| 🎬 **[remade_ffmpeg_rs](https://github.com/Remade-With-Rust/remade_ffmpeg_rs)** | **Our FFmpeg alternative.** Drop-in `ffmpeg` and `ffprobe` binaries — demux → decode → filter → encode → mux, rebuilt as composable Rust crates with **zero GPL/LGPL**. Apache-2.0. `rusty_h264` is its H.264 codec. |
| 🧠 **[FFAI](https://github.com/Remade-With-Rust/FFAI)** | **Our sister project: media *for* AI.** "The AI media toolkit, remade with rust." Embedded ASR + TTS (**Mercury**), OCR (**Carmenta**) and vision-language captioning (**Argus**) behind an ffmpeg-style, swap-by-name architecture — no Python, no CUDA. MIT OR Apache-2.0. |
| 🌐 **[Mata Network](https://www.mata.network/)** | **The home page.** *"Stop sacrificing your privacy for convenience."* Sovereign, self-hostable privacy infrastructure — wallet & identity, password manager, contact manager, and a browser extension that stops information leaking as you browse. Remade With Rust is its open-source arm. |

→ All projects: **[github.com/Remade-With-Rust](https://github.com/Remade-With-Rust)**

<!-- /ORG BOILERPLATE -->

## License

MIT OR Apache-2.0, at your option ([LICENSE-MIT](https://github.com/Remade-With-Rust/freehold-light/blob/freehold-light-v0.20.0-2/LICENSE-MIT), [LICENSE-APACHE](https://github.com/Remade-With-Rust/freehold-light/blob/freehold-light-v0.20.0-2/LICENSE-APACHE)).

Copyright notices for all code in this app, including code it builds on, are kept unchanged in the licence files and [NOTICE](https://github.com/Remade-With-Rust/freehold-light/blob/freehold-light-v0.20.0-2/NOTICE) on every release tag. Other projects' names and logos were removed from this build.

One crate differs: `crates/segment` ports Apache-2.0 code from Hugging Face Transformers and is licensed under Apache-2.0 only. The SAM 3 weights and the optional RawNIND denoise checkpoint are not part of Freehold Light and are never distributed with it; NOTICE gives their terms.

Third-party material bundled with the program is listed in [NOTICE](NOTICE), with the per-item list in assets/ATTRIBUTION.md. The licence files are on the tag.

## About Mata Network

Freehold Light is part of the [remade-with-rust](https://github.com/remade-with-rust)
portfolio from [Mata Network](https://www.mata.network/): the default creative
toolkit for MATA's sovereign, distributed cloud.
