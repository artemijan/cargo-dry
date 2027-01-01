//! Finds duplicated Rust code, with rules modelled on RustRover's
//! "Duplicated code fragment" inspection. See the README for the rules.

mod config;
mod duplicates;
mod files;
mod lexer;
mod server;
mod tree;

pub use config::{Config, Severity};
pub use duplicates::{DEFAULT_MIN_SIZE, Place, find, outermost};
pub use files::{DEFAULT_MAX_FILE_BYTES, Filter, Loaded, load};
pub use server::serve;
pub use tree::SourceFile;

/// Runs `f` on a thread pool whose stacks are deep enough for heavily nested code.
pub fn with_deep_stacks<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    rayon::ThreadPoolBuilder::new()
        .stack_size(256 << 20)
        .build()
        .expect("cannot start worker threads")
        .install(f)
}
