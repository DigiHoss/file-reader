# File-reader

A small utility to read and optionally search a file, with options to show line numbers.

Summary

- Reads a file path from the command line and prints its contents.
- Supports `--lines` to show line numbers and `--search <keyword>` to filter lines that contain a keyword.

Usage

Build:

```powershell
cargo build --release
```

Run:

```powershell
cargo run --release -- path/to/file [--lines] [--search <keyword>]
```

Example

```powershell
cargo run --release -- sample.txt --lines --search TODO
```

Notes / Next steps

- Add proper CLI argument parsing (e.g., `clap`) for clearer options and help text.
- Add unit tests for the search behavior.

License

MIT — see LICENSE file.
