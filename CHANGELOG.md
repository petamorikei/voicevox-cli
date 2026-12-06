# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.1] - 2026-12-06

### Added
- GitHub Actions: CI (check, fmt, clippy and tests on Linux; builds on Linux x64/arm64 and macOS) and releases with prebuilt binaries for macOS arm64 and Linux x64/arm64 when a commit pushed to `main` with a version tag passes CI

### Fixed
- Half-width `.`, `!` and `?` no longer split text in the middle of a word or number: they end a sentence only before whitespace or the end of the text, so `0.5秒` and `v0.9.0` are synthesized in one piece instead of being read as separate fragments

## [0.1.0] - 2026-10-31

### Added
- `vvsay`: text-to-speech with VOICEVOX CORE linked directly, playing with mpv or saving a WAV file (`-o`)
- Input from an argument, a file (`-t`) or stdin
- Voice selection with `-n`/`-s`/`--style-id` and presets in `~/.config/vvsay/config.toml` (`-p`, `default_preset`); CLI options override the preset field by field
- `--speed`, `--pitch`, `--intonation`, `--volume`, `--pre-phoneme-length` and `--post-phoneme-length`
- `--list-narrator`, `--list-style` and `--list-presets`
- Streaming playback that starts after the first sentence, with long sentences synthesized in segments to bound memory use
- `--queue`: waits until other playback finishes and plays in the order of invocation
- `--bg`: runs in the background
- `--setup` (and `--accept-terms`): downloads the VOICEVOX CORE assets with the official downloader
- macOS and Linux support (Linux tested on arm64)
