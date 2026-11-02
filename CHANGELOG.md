# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.4.0] - 2026-11-02

This release adds new editing keys, better tab completion and a configurable
prompt. It makes `defmt` and JSON support opt-in and closes several UTF-8
soundness holes in the input buffer. It contains breaking changes; see below.

### Added

- Forward delete (`Del`), `Home` and `End` keys on the command line.
- `Bareminal::with_prompt(writer, prompt)` (sync and async) to set a custom
  prompt such as `board> `. `Bareminal::new` keeps the default `❯ ` prompt
  (`DEFAULT_PROMPT`).
- Optional `json` feature for `write_json`.
- Optional `defmt` feature for the `defmt::Format` impl of `RuntimeError`.

### Changed

- Tab completion fills in as far as all candidates agree, instead of picking
  one. Pressing `Tab` a second time lists the remaining alternatives.
- **Breaking:** `serde`, `serde-json-core` and `heapless/serde` are now
  optional. `write_json` is only available with the `json` feature.
- **Breaking:** `async-no-std` no longer enables `defmt`. Add the `defmt`
  feature explicitly if you need it. This lets crates without a
  `#[global_logger]`, such as host-side unit tests, link again.
- **Breaking:** `Buffer`, `Cmdline` and the input parser take `char` instead of
  raw bytes, so the buffer can only ever hold valid UTF-8:
  - `Buffer::write_char(char)` and `Buffer::write_at_char_pos(char, pos)`
  - `Cmdline::insert_char(char)`
  - `Utf8Accumulator::push` returns `Option<char>`
  - `InputType::Char(char)`; `InputType` no longer has a lifetime parameter
- **Breaking:** `Buffer::from_str` returns `Err(())` for input that does not
  fit, instead of silently truncating it. A command that is too long is no
  longer run in truncated form.
- `bareminal_macros` uses `syn` 3.

### Fixed

- Overlong UTF-8 sequences (e.g. `E0 80 80`) from terminal input were accepted
  as characters and produced an invalid `&str` (undefined behaviour).
- Pretty-printed JSON with non-ASCII strings created invalid `&str`s
  (undefined behaviour). Running out of buffer space in the middle of such a
  string could leave a partial character in the buffer.
- `Tokens::iter_from` with an offset inside a multi-byte character created an
  invalid `&str`. It now returns an empty iterator.
- The free function `buffer::byte_index`, which skips UTF-8 validation, is no
  longer public.
- The `defmt` message for `RuntimeError::ReadFailed` said "Write failed".

[0.4.0]: https://codeberg.org/bitflak/bareminal/compare/fc36725...v0.4.0
