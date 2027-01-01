# cargo-dry

Finds duplicated Rust code, including copies whose variables were renamed. The rules are modelled on
RustRover's "Duplicated code fragment" inspection. This project is not affiliated with JetBrains.

    cargo install --git https://github.com/artemijan/cargo-dry
    cargo dry                    # the current folder
    cargo dry --json src         # machine-readable
    cargo dry --min-size 80      # only larger duplicates

The exit code is 0 without duplicates, 1 with duplicates and 2 on errors, so it can be used in CI.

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

- In one real project RustRover reported a pair of files that cargo-dry does not. The cause is not known yet.
- Code that is not valid Rust can give different results. cargo-dry names the files it could not parse cleanly.
- Inspection settings and suppressions in the IDE are not read.

## License

[MIT](LICENSE)
