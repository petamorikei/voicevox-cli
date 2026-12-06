# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

`voicevox-cli` provides the `vvsay` command: a text-to-speech CLI built on VOICEVOX CORE (`voicevox_core` Rust crate, linked directly).
It is the VOICEVOX counterpart of `voicepeak-cli` (`vpsay`): presets, auto-play with mpv, stdin/file input, `--bg`.

## Development Commands

`voicevox_core` builds Open JTalk with CMake. In this environment CMake comes from mise without a global version, so run cargo through it:

- `mise exec cmake@4.4.3 -- cargo build`
- `mise exec cmake@4.4.3 -- cargo test`
- `mise exec cmake@4.4.3 -- cargo clippy --all-targets`
- `cargo fmt`
- CI (`.github/workflows/ci.yml`) runs check/fmt/clippy/test on Linux and builds on Linux x64/arm64 and macOS; Windows is not supported

Runtime assets (ONNX Runtime, Open JTalk dictionary, VVM models) live in `~/.local/share/vvsay` (see README). Tests do not need them; manual runs do.

## Architecture

Library + binary crate, no `mod.rs`:

- `src/cli.rs` - clap definition and the main flow (input → voice resolution → optional fork → synthesis → play/save)
- `src/config.rs` - `~/.config/vvsay/config.toml`, presets, precedence (CLI > preset > VOICEVOX defaults)
- `src/assets.rs` - Locating assets, scanning VVM metadata (without loading models) to resolve a voice to a style ID and VVM file
- `src/engine.rs` - `VoiceParams` validation, Synthesizer setup (loads only the needed VVM), segmented and streamed synthesis
- `src/text_splitter.rs` - Sentence splitting so playback can start after the first sentence (sentences themselves are never split, to keep whole-sentence intonation)
- `src/wav.rs` - WAV parsing/encoding
- `src/player.rs` - mpv fed with raw PCM through stdin, so sentences can be appended while playing
- `src/queue.rs` - `--queue` ticket queue shared between processes (JSON state + file lock in `~/.local/state/vvsay`)
- `src/setup.rs` - `--setup`: fetches the official downloader (version + SHA-256 pinned), runs it with the terminal attached

## Things to keep in mind

- **Fork before ONNX Runtime is initialized** (`--bg`). Voice resolution and parameter validation run before the fork so that errors reach the caller. `VoiceModelFile::open` in the blocking API does not spawn threads.
- **Memory grows faster than linearly with the audio length of one synthesis call** (12 s ≈ 0.7 GB, 47 s ≈ 2.5 GB, 95 s ≈ 6.6 GB peak RSS, mostly in `create_audio_feature`). `Engine::synthesize` therefore splits each AudioQuery into segments of ≤30 s at accent phrase boundaries (preferring phrases followed by a pause) and pads long leading/trailing silence with zero samples. `speed` must be > 0: VOICEVOX's type accepts 0, which makes the audio length `usize::MAX`.
- **Streaming**: each segment goes through `create_audio_feature` and is then `render`ed in growing slices (0.5 s, 1 s, 3 s, ...), passed to a sink as soon as each slice is ready. The joined slices are bit-identical to `synthesis` of the whole segment (verified), and first audio comes ~0.15 s after the engine is ready regardless of the sentence length.
- **Queue entries are tied to both vvsay and its mpv**: mpv keeps playing buffered PCM after vvsay is killed, so an entry is pruned only when both PIDs are dead.
- The downloader may install a different ONNX Runtime version than `Onnxruntime::LIB_RECOMMENDED_VERSIONED_FILENAME`; the library is found by prefix.
- **Terms of use in `--setup`**: by default stdin is passed through to the downloader and the user answers (piping answers in is allowed by the official downloader; do not block it). `--accept-terms` answers "y" itself; the downloader's pager reads keys from the terminal even with piped stdin, so stdout is piped through vvsay (minus prints the text instead of paging when stdout is not a TTY). The re-download confirmation reads stdin byte by byte so piped answers for the downloader are not consumed. When bumping `voicevox_core`, update `DOWNLOADER_VERSION` and the SHA-256 table in `src/setup.rs` (digests are on the GitHub release) and the manual URLs in the READMEs.
- Parallel synthesis was measured and rejected: ONNX Runtime already uses all cores (~10% gain at the cost of loading the model per synthesizer).
- **Sentence splitting**: half-width `.`, `!` and `?` end a sentence only before whitespace or the end of the text, so that `0.5` or `v0.9.0` is synthesized in one piece; full-width endings and line breaks always do. `vpsay` uses the same rule.

## Release

- Record changes in `CHANGELOG.md` (Keep a Changelog).
- vvsay is not published to crates.io: `voicevox_core` is only available from git, and crates.io rejects git dependencies (`publish = false`). Publish it there if `voicevox_core` is ever released on crates.io.
- When CI succeeds on a push to `main` and the pushed commit has a `vX.Y.Z` tag matching `Cargo.toml` (push the tag together with the commit, e.g. `git push --atomic origin main vX.Y.Z`), `.github/workflows/release.yml` creates a GitHub Release with binaries for macOS arm64 and Linux x64/arm64. Pushing a tag on its own triggers nothing. Linux binaries are built in a Debian 12 container for an older glibc; the macOS binary targets macOS 13.
