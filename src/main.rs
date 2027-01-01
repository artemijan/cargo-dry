use std::io::{self, BufWriter, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use cargo_dry::{DEFAULT_MIN_SIZE, Loaded, Place, SourceFile};
use clap::Parser;
use serde_json::json;

/// Find duplicated Rust code.
///
/// Exits with 0 if there is none, 1 if there is, and 2 on errors.
#[derive(Parser)]
#[command(name = "cargo dry", bin_name = "cargo dry", version)]
struct Args {
    /// Files or folders to analyse
    #[arg(default_value = ".")]
    paths: Vec<PathBuf>,
    /// Smallest duplicate to report, in tokens without commas, plus 3 per code block
    #[arg(long, default_value_t = DEFAULT_MIN_SIZE)]
    min_size: usize,
    /// Print the groups as JSON; `start` and `end` are byte offsets
    #[arg(long)]
    json: bool,
}

fn main() -> ExitCode {
    // `cargo dry` runs `cargo-dry dry`.
    let mut arguments: Vec<_> = std::env::args_os().collect();
    if arguments.get(1).is_some_and(|a| a == "dry") {
        arguments.remove(1);
    }
    let args = Args::parse_from(arguments);
    match cargo_dry::with_deep_stacks(|| run(&args)) {
        Ok(code) => code,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &Args) -> io::Result<ExitCode> {
    let Loaded { files, errors } = cargo_dry::load(&args.paths);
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

    let groups = cargo_dry::find(&files, args.min_size);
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
    Ok(if !errors.is_empty() {
        ExitCode::from(2)
    } else {
        ExitCode::from(u8::from(!groups.is_empty()))
    })
}

fn lines(files: &[SourceFile], place: &Place) -> (usize, usize) {
    let file = &files[place.file];
    (
        file.line(place.start),
        file.line(place.end.saturating_sub(1).max(place.start)),
    )
}
