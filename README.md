# cargo-dry

Finds duplicated Rust code, including copies whose variables were renamed. The rules are modelled on
RustRover's "Duplicated code fragment" inspection. This project is not affiliated with JetBrains.

Install it from crates.io:

    cargo install cargo-dry

or the latest version from GitHub:

    cargo install --git https://github.com/artemijan/cargo-dry

Then run it:

    cargo dry                    # the current folder
    cargo dry --json src         # machine-readable
    cargo dry --min-size 80      # only larger duplicates

The exit code is 0 without duplicates (or up to `max-groups`), 1 with duplicates and 2 on errors, so it can be used in CI.

## Settings

Set defaults in `Cargo.toml`. Everything is optional:

```toml
[package.metadata.dry]            # or [workspace.metadata.dry]
min-size = 60                     # smallest duplicate to report, in tokens; default 45
max-groups = 12                   # fail only above this many groups; default 0
exclude = ["src/generated/", "*_pb.rs"]   # .gitignore syntax, relative to this Cargo.toml
tests = true                      # also analyse tests/ and benches/; default false
max-file-bytes = 500_000          # leave out files this large or larger; default 102400
severity = "hint"                 # in editors: "warning", "info" or "hint"; default "info"
```

`--min-size`, `--max-groups`, `--tests`, `--tests=false` and `--max-file-bytes` override the file. `--exclude` adds to it.

The settings come from the nearest `Cargo.toml` with a `dry` table, in or above the first path given. So a
workspace member uses the workspace's settings unless it has its own, and a run at the workspace root uses
only the workspace's. Settings are not merged. A misspelled setting is an error.

### Adopting it in an existing project

Set `max-groups` to the current number of groups. CI then fails only when the number grows, and a note tells
you when it can be lowered. It counts groups, so a new duplicate goes unnoticed if another one was removed.

### Keeping a copy on purpose

```rust
// dry:ignore: the two protocols will diverge
fn encode_v2(message: &Message) -> Vec<u8> {
```

The comment has to be alone on the line above the item, statement or other element. That element and
everything in it is left out. Its other copies are still reported if at least two remain. It has no effect
inside macro calls.

Any setting that changes what is analysed or its minimum size also makes the results differ from RustRover's.

## Editors

`cargo-dry --lsp` is a language server. It marks the first line of every duplicate in the project, names the
other copies, and offers a quick fix that adds `// dry:ignore`. It checks again when a Rust file or
`Cargo.toml` is saved, and uses the same settings as the command, except `max-groups`.

It is newer than version 0.1.0 on crates.io. Until the next release, install it from GitHub as shown above.

Editors need to be told to start it for Rust files, next to rust-analyzer. In Neovim 0.11 or later:

```lua
vim.lsp.config("cargo_dry", {
  cmd = { "cargo-dry", "--lsp" },
  filetypes = { "rust" },
  root_markers = { "Cargo.lock", ".git" },
})
vim.lsp.enable("cargo_dry")
```

## Rules

Measured by running RustRover 2026.3.3 on test code; nothing was decompiled.

**What can match.** Any single syntax element: item, statement, expression, pattern, type, `else` branch,
match body, macro arguments. Not a bare code block, a run of statements, a match arm, or a list
(arguments, parameters, generics, `where`, `impl`/`trait` members).

**Size.** Tokens, without commas, +3 per code block. Minimum 45. No upper limit was found (tested to 8000).

**Ignored.** Whitespace, comments, commas, names of bindings and parameters, and the last segment of a path
used as a value (`x`, `MAX` and `None` are all equal; so are `A::x` and `A::y`).

**Compared.** Names of functions, methods, fields, types, macros, labels and lifetimes; literals (including
`"{x}"` in format strings), operators, `mut`, `pub`, attributes, `self`.

**Operand order.** `a + b` equals `b + a`, also for `* && || == !=`. `a < b` equals `b > a`, `<=` likewise.
Only the two operands of one operator are swapped; longer chains are not reordered.

**Macros.** Arguments of `vec!`, `assert*!`, `concat!`, `env!` and the `format!` family are parsed as
expressions. Any other macro (`info!`, `json!`, `dbg!` ...) is compared token by token, so variable names count.

**Nesting.** A smaller group inside a larger duplicate is shown only if one of its copies is outside it.
RustRover's warning list counts places, not groups, and only the outermost of overlapping places.

**Skipped.** Files of 100 KiB or more, and a crate's `tests/` and `benches/`. `examples/` and inline
`#[cfg(test)]` code are included.

Files that `.gitignore` excludes, hidden files and build output are skipped too.

## Known differences from RustRover

- RustRover can report unrelated code as a duplicate, apparently when the hashes of two fragments happen to be
  equal. In one large project it paired a 10-line `match` with a 2-line function call. cargo-dry uses longer
  hashes, which makes this practically impossible.
- Code that is not valid Rust can give different results. cargo-dry names the files it could not parse cleanly.
- Inspection settings and suppressions in the IDE are not read.

## License

[MIT](LICENSE)
