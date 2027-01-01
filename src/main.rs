use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use cargo_dry::{Config, DEFAULT_MIN_SIZE, Filter, Loaded, Place, SourceFile};
use clap::Parser;
use serde_json::json;

/// Find duplicated Rust code.
///
/// Exits with 0 if there is none or no more than allowed, 1 if there is, and 2 on errors.
///
/// Defaults can be set in Cargo.toml, under [package.metadata.dry] or [workspace.metadata.dry]:
/// min-size, max-groups, exclude, tests, max-file-bytes and severity.
#[derive(Parser)]
#[command(name = "cargo dry", bin_name = "cargo dry", version)]
struct Args {
    /// Files or folders to analyse
    #[arg(default_value = ".")]
    paths: Vec<PathBuf>,
    /// Smallest duplicate to report, in tokens without commas, plus 3 per code block [default: 45]
    #[arg(long, value_name = "TOKENS")]
    min_size: Option<usize>,
    /// Accept up to this many groups of duplicates [default: 0]
    #[arg(long, value_name = "GROUPS")]
    max_groups: Option<usize>,
    /// Leave out matching files, in .gitignore syntax relative to the current folder; repeatable,
    /// and added to those in Cargo.toml
    #[arg(long, value_name = "PATTERN")]
    exclude: Vec<String>,
    /// Also analyse the `tests` and `benches` folders of packages
    #[arg(long, value_name = "BOOL", num_args = 0..=1, require_equals = true, default_missing_value = "true")]
    tests: Option<bool>,
    /// Leave out files of this size or larger [default: 102400]
    #[arg(long, value_name = "BYTES")]
    max_file_bytes: Option<u64>,
    /// Print the groups as JSON; `start` and `end` are byte offsets
    #[arg(long)]
    json: bool,
    /// Run as a language server on standard input and output, for editors
    #[arg(long, exclusive = true)]
    lsp: bool,
}

fn main() -> ExitCode {
    // `cargo dry` runs `cargo-dry dry`.
    let mut arguments: Vec<_> = std::env::args_os().collect();
    if arguments.get(1).is_some_and(|a| a == "dry") {
        arguments.remove(1);
    }
    let args = Args::parse_from(arguments);
    let result = if args.lsp {
        cargo_dry::serve().map(|()| ExitCode::SUCCESS)
    } else {
        cargo_dry::with_deep_stacks(|| run(&args))
    };
    match result {
        Ok(code) => code,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &Args) -> io::Result<ExitCode> {
    let config = match args.paths.first() {
        Some(path) => Config::find(path).map_err(io::Error::other)?,
        None => Config::default(),
    };
    let mut filter = Filter::from_config(&config).map_err(io::Error::other)?;
    filter.tests = args.tests.unwrap_or(filter.tests);
    filter.max_file_bytes = args.max_file_bytes.unwrap_or(filter.max_file_bytes);
    filter
        .exclude(Path::new("."), &args.exclude)
        .map_err(io::Error::other)?;
    let min_size = args
        .min_size
        .or(config.min_size)
        .unwrap_or(DEFAULT_MIN_SIZE);
    let max_groups = args.max_groups.or(config.max_groups).unwrap_or(0);

    let Loaded { files, errors } = cargo_dry::load(&args.paths, &filter);
    for error in &errors {
        eprintln!("error: {error}");
    }
    let unclear: Vec<_> = files
        .iter()
        .filter(|f| f.has_errors)
        .map(|f| f.path.as_str())
        .collect();
    if !unclear.is_empty() {
        let more = if unclear.len() > 5 { ", ..." } else { "" };
        let shown = unclear[..unclear.len().min(5)].join(", ");
        eprintln!(
            "warning: {} file(s) did not parse cleanly, results there are less reliable: {shown}{more}",
            unclear.len()
        );
    }

    let groups = cargo_dry::find(&files, min_size);
    let mut out = BufWriter::new(io::stdout().lock());
    if args.json {
        let json: Vec<Vec<_>> = groups
            .iter()
            .map(|group| {
                let place = |p: &Place| {
                    let (first, last) = lines(&files, p);
                    json!({"file": files[p.file].path, "start_line": first, "end_line": last, "start": p.start, "end": p.end})
                };
                group.iter().map(place).collect()
            })
            .collect();
        serde_json::to_writer_pretty(&mut out, &json)?;
        writeln!(out)?;
    } else {
        for group in &groups {
            writeln!(out, "Duplicated code, {} places:", group.len())?;
            for place in group {
                let (first, last) = lines(&files, place);
                writeln!(out, "  {}:{first}-{last}", files[place.file].path)?;
            }
        }
        let places = cargo_dry::outermost(&groups).len();
        writeln!(
            out,
            "{} groups, {places} places, {} files analysed",
            groups.len(),
            files.len()
        )?;
    }
    out.flush()?;
    if groups.len() > max_groups && max_groups > 0 {
        eprintln!(
            "error: {} groups of duplicates, but max-groups is {max_groups}",
            groups.len()
        );
    } else if groups.len() < max_groups {
        eprintln!(
            "note: max-groups is {max_groups} and can be lowered to {}",
            groups.len()
        );
    }
    Ok(if !errors.is_empty() {
        ExitCode::from(2)
    } else {
        ExitCode::from(u8::from(groups.len() > max_groups))
    })
}

fn lines(files: &[SourceFile], place: &Place) -> (usize, usize) {
    let file = &files[place.file];
    (
        file.line(place.start),
        file.line(place.end.saturating_sub(1).max(place.start)),
    )
}
