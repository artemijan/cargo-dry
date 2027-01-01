//! A language server that shows duplicates in an editor.

use std::collections::{BTreeMap, HashMap};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use lsp_server::{Connection, ErrorCode, Message, Notification, Request, Response};
use serde_json::{Value, json};
use url::Url;

use crate::config::{Config, Severity};
use crate::duplicates::{DEFAULT_MIN_SIZE, Place, find, outermost};
use crate::files::{Cache, Filter};
use crate::tree::SourceFile;

const SOURCE: &str = "cargo-dry";
/// A check starts when nothing has changed for this long, so that many changes cause one check.
const QUIET: Duration = Duration::from_millis(150);
/// A check starts after this long, even if there are more changes.
const MAX_DELAY: Duration = Duration::from_secs(1);
/// How many other places a message names.
const NAMED_PLACES: usize = 3;
/// Parsing and walking deeply nested code needs deep stacks.
const STACK_SIZE: usize = 256 << 20;

/// A file that is open in the editor.
struct Document {
    text: String,
    version: Value,
    unsaved: bool,
}

type Documents = Arc<Mutex<HashMap<PathBuf, Document>>>;

fn lock(documents: &Documents) -> MutexGuard<'_, HashMap<PathBuf, Document>> {
    documents.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Serves an editor on standard input and output until it disconnects.
///
/// # Errors
/// If the editor does not follow the protocol, or the connection breaks.
pub fn serve() -> io::Result<()> {
    let server = thread::Builder::new().stack_size(STACK_SIZE).spawn(run)?;
    server
        .join()
        .unwrap_or_else(|_| Err(io::Error::other("the language server crashed")))
}

fn run() -> io::Result<()> {
    let (connection, io_threads) = Connection::stdio();
    let (id, client) = connection.initialize_start().map_err(io::Error::other)?;
    let capabilities = json!({
        "capabilities": {
            "textDocumentSync": {"openClose": true, "change": 1, "save": true},
            "codeActionProvider": {"codeActionKinds": ["quickfix"]},
        },
        "serverInfo": {"name": SOURCE, "version": env!("CARGO_PKG_VERSION")},
    });
    connection
        .initialize_finish(id, capabilities)
        .map_err(io::Error::other)?;
    if client["capabilities"]["workspace"]["didChangeWatchedFiles"]["dynamicRegistration"] == true {
        send(&connection, watch_files());
    }

    let documents = Documents::default();
    let (changed, changes) = channel();
    let sender = connection.sender.clone();
    let roots = roots(&client);
    let checker = Checker {
        roots: roots.iter().cloned().map(Root::new).collect(),
        link_places: client["capabilities"]["textDocument"]["publishDiagnostics"]["relatedInformation"]
            == true,
        documents: Arc::clone(&documents),
        send: Box::new(move |message| {
            let _ = sender.send(message);
        }),
    };
    let checks = thread::spawn(move || crate::with_deep_stacks(|| checker.run(changes)));
    // The first check.
    request_check(&changed);

    for message in &connection.receiver {
        match message {
            Message::Request(request) => {
                if connection
                    .handle_shutdown(&request)
                    .map_err(io::Error::other)?
                {
                    break;
                }
                send(&connection, answer(request, &documents));
            }
            Message::Notification(notification) => {
                if update(&notification, &documents, &roots) {
                    request_check(&changed);
                }
            }
            Message::Response(_) => {}
        }
    }

    drop(changed);
    drop(connection);
    let _ = checks.join();
    io_threads.join()
}

/// Fails only when the other side is gone, and then the receiving loops end too.
fn send(connection: &Connection, message: impl Into<Message>) {
    let _ = connection.sender.send(message.into());
}

fn request_check(changed: &Sender<()>) {
    let _ = changed.send(());
}

fn path_of(uri: &Value) -> Option<PathBuf> {
    Url::parse(uri.as_str()?).ok()?.to_file_path().ok()
}

fn uri_of(path: &str) -> Option<String> {
    Url::from_file_path(path).ok().map(String::from)
}

/// The folders that are open in the editor.
fn roots(client: &Value) -> Vec<PathBuf> {
    let folders = client["workspaceFolders"].as_array();
    let folders: Vec<_> = folders
        .into_iter()
        .flatten()
        .filter_map(|folder| path_of(&folder["uri"]))
        .collect();
    if folders.is_empty() {
        path_of(&client["rootUri"]).into_iter().collect()
    } else {
        folders
    }
}

/// Asks the editor to report changes that were made outside of it.
fn watch_files() -> Request {
    let watchers =
        ["**/*.rs", "**/Cargo.toml", "**/.gitignore"].map(|glob| json!({"globPattern": glob}));
    let registration = json!({
        "id": "files",
        "method": "workspace/didChangeWatchedFiles",
        "registerOptions": {"watchers": watchers},
    });
    let parameters = json!({"registrations": [registration]});
    Request::new(
        "watch".to_owned().into(),
        "client/registerCapability".to_owned(),
        parameters,
    )
}

/// Whether a file is in a `target` folder of a project, where builds write many files.
fn is_output(path: &Path, roots: &[PathBuf]) -> bool {
    roots
        .iter()
        .filter_map(|root| path.strip_prefix(root).ok())
        .any(|path| path.components().any(|part| part.as_os_str() == "target"))
}

/// Keeps track of open files. Returns whether the project has to be checked again.
fn update(notification: &Notification, documents: &Documents, roots: &[PathBuf]) -> bool {
    let parameters = &notification.params;
    if notification.method == "workspace/didChangeWatchedFiles" {
        let changes = parameters["changes"].as_array().into_iter().flatten();
        return changes
            .filter_map(|change| path_of(&change["uri"]))
            .any(|path| !is_output(&path, roots));
    }
    let document = &parameters["textDocument"];
    let Some(path) = path_of(&document["uri"]) else {
        return false;
    };
    let mut documents = lock(documents);
    match notification.method.as_str() {
        "textDocument/didOpen" => {
            let text = document["text"].as_str().unwrap_or_default().to_owned();
            let version = document["version"].clone();
            documents.insert(
                path,
                Document {
                    text,
                    version,
                    unsaved: false,
                },
            );
            false
        }
        "textDocument/didChange" => {
            let change = parameters["contentChanges"]
                .as_array()
                .and_then(|changes| changes.last());
            if let (Some(open), Some(text)) = (
                documents.get_mut(&path),
                change.and_then(|change| change["text"].as_str()),
            ) {
                text.clone_into(&mut open.text);
                open.version = document["version"].clone();
                open.unsaved = true;
            }
            false
        }
        "textDocument/didSave" => {
            if let Some(open) = documents.get_mut(&path) {
                open.unsaved = false;
            }
            true
        }
        // Without its unsaved changes, the file is what it is on disk.
        "textDocument/didClose" => documents.remove(&path).is_some_and(|closed| closed.unsaved),
        _ => false,
    }
}

fn answer(request: Request, documents: &Documents) -> Response {
    if request.method == "textDocument/codeAction" {
        return Response::new_ok(request.id, code_actions(&request.params, documents));
    }
    let message = format!("{} is not supported", request.method);
    Response::new_err(request.id, ErrorCode::MethodNotFound as i32, message)
}

/// Offers to add `// dry:ignore` above duplicates, where that has an effect.
fn code_actions(parameters: &Value, documents: &Documents) -> Vec<Value> {
    let context = &parameters["context"];
    let wanted = context["only"]
        .as_array()
        .is_none_or(|kinds| kinds.iter().any(|kind| kind == "" || kind == "quickfix"));
    let uri = &parameters["textDocument"]["uri"];
    let Some(path) = path_of(uri).filter(|_| wanted) else {
        return Vec::new();
    };
    let text = match lock(documents).get(&path) {
        Some(open) => open.text.clone(),
        None => return Vec::new(),
    };
    let diagnostics = context["diagnostics"].as_array().into_iter().flatten();
    diagnostics
        .filter(|diagnostic| diagnostic["source"] == SOURCE)
        .filter_map(|diagnostic| {
            let start = &diagnostic["range"]["start"];
            let line = usize::try_from(start["line"].as_u64()?).ok()?;
            let character = usize::try_from(start["character"].as_u64()?).ok()?;
            let comment = ignore_comment(&text, line, character)?;
            let position = json!({"line": line, "character": 0});
            let edit = json!({"range": {"start": position, "end": position}, "newText": comment});
            Some(json!({
                "title": "Keep this duplicate (add dry:ignore)",
                "kind": "quickfix",
                "diagnostics": [diagnostic],
                "edit": {"changes": {uri.as_str()?: [edit]}},
            }))
        })
        .collect()
}

/// The comment line to insert before `line` to ignore the code at a position. `None` if a comment
/// there would not have that effect.
fn ignore_comment(text: &str, line: usize, character: usize) -> Option<String> {
    let line_start = *line_starts(text).get(line)?;
    let code = text[line_start..].lines().next()?;
    let indent = &code[..code.len() - code.trim_start().len()];
    let comment = format!("{indent}// dry:ignore\n");

    let mut units = 0;
    let column = code.char_indices().find_map(|(i, c)| {
        let found = units >= character;
        units += c.len_utf16();
        found.then_some(i)
    })?;
    let changed = format!("{}{comment}{}", &text[..line_start], &text[line_start..]);
    let changed = SourceFile::parse(String::new(), changed);
    changed
        .is_ignored_at(line_start + comment.len() + column)
        .then_some(comment)
}

fn line_starts(text: &str) -> Vec<usize> {
    std::iter::once(0)
        .chain(text.match_indices('\n').map(|(i, _)| i + 1))
        .collect()
}

/// An open folder and what is known about it.
struct Root {
    path: PathBuf,
    cache: Cache,
    /// What the editor shows, by file, with the version of the text it is for.
    shown: HashMap<String, (Value, Vec<Value>)>,
    /// The last problem with the settings, to report it once.
    problem: Option<String>,
}

impl Root {
    fn new(path: PathBuf) -> Self {
        Self {
            path,
            cache: Cache::default(),
            shown: HashMap::new(),
            problem: None,
        }
    }
}

/// Searches for duplicates in the background.
struct Checker {
    roots: Vec<Root>,
    /// Whether the editor shows links to the other places.
    link_places: bool,
    documents: Documents,
    send: Box<dyn Fn(Message) + Send>,
}

impl Checker {
    fn run(mut self, changes: Receiver<()>) {
        while changes.recv().is_ok() {
            let started = Instant::now();
            while started.elapsed() < MAX_DELAY && changes.recv_timeout(QUIET).is_ok() {}
            for root in &mut self.roots {
                let (texts, versions) = {
                    let documents = lock(&self.documents);
                    let texts = documents
                        .iter()
                        .map(|(path, open)| (path.clone(), open.text.clone()));
                    let versions = documents
                        .iter()
                        .map(|(path, open)| (path.display().to_string(), open.version.clone()));
                    (texts.collect(), versions.collect())
                };
                let messages = match check(root, &texts, self.link_places) {
                    Ok(found) => {
                        root.problem = None;
                        changes_to_show(root, found, &versions)
                    }
                    Err(problem) if root.problem.as_ref() != Some(&problem) => {
                        let message = json!({"type": 1, "message": format!("{SOURCE}: {problem}")});
                        root.problem = Some(problem);
                        vec![Notification::new("window/showMessage".to_owned(), message)]
                    }
                    Err(_) => Vec::new(),
                };
                for message in messages {
                    (self.send)(message.into());
                }
            }
        }
    }
}

/// Diagnostics for all duplicates in a folder, by file.
fn check(
    root: &mut Root,
    texts: &HashMap<PathBuf, String>,
    link_places: bool,
) -> Result<BTreeMap<String, Vec<Value>>, String> {
    let config = Config::find(&root.path)?;
    let filter = Filter::from_config(&config)?;
    let min_size = config.min_size.unwrap_or(DEFAULT_MIN_SIZE);
    let files = root.cache.load(&root.path, &filter, min_size, texts);
    let groups = find(&files, min_size);
    // Nested elements can be the same code, such as a file and the only function in it.
    let separate: Vec<Vec<Place>> = groups
        .iter()
        .map(|group| outermost(std::slice::from_ref(group)))
        .collect();
    let group_of: HashMap<Place, &Vec<Place>> = separate
        .iter()
        .flat_map(|group| group.iter().map(move |place| (*place, group)))
        .collect();
    let severity = match config.severity.unwrap_or_default() {
        Severity::Warning => 2,
        Severity::Info => 3,
        Severity::Hint => 4,
    };

    let mut lines: HashMap<usize, Vec<usize>> = HashMap::new();
    for place in groups.iter().flatten() {
        lines
            .entry(place.file)
            .or_insert_with(|| line_starts(&files[place.file].text));
    }
    let view = |place: Place| View {
        file: &files[place.file],
        lines: &lines[&place.file],
        place,
    };

    let mut found: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for place in outermost(&groups) {
        let others: Vec<View> = group_of[&place]
            .iter()
            .filter(|other| **other != place)
            .map(|other| view(*other))
            .collect();
        let this = view(place);
        let mut diagnostic = json!({
            "range": this.first_line(),
            "severity": severity,
            "source": SOURCE,
            "message": message(&this, &others, &root.path),
        });
        if link_places {
            diagnostic["relatedInformation"] = others
                .iter()
                .filter_map(|other| {
                    let location = json!({"uri": uri_of(&other.file.path)?, "range": other.first_line()});
                    Some(json!({"location": location, "message": format!("The same code, {}", other.line_numbers())}))
                })
                .collect();
        }
        found
            .entry(this.file.path.clone())
            .or_default()
            .push(diagnostic);
    }
    Ok(found)
}

fn message(this: &View, others: &[View], root: &Path) -> String {
    let mut names: Vec<String> = others
        .iter()
        .take(NAMED_PLACES)
        .map(|other| other.name(root))
        .collect();
    if others.len() > NAMED_PLACES {
        names.push(format!("{} more", others.len() - NAMED_PLACES));
    }
    let last = names.pop().unwrap_or_default();
    let names = if names.is_empty() {
        last
    } else {
        format!("{} and {last}", names.join(", "))
    };
    format!("Duplicated code ({}), also in {names}", this.line_numbers())
}

/// Messages for the files whose diagnostics have to change in the editor.
fn changes_to_show(
    root: &mut Root,
    found: BTreeMap<String, Vec<Value>>,
    versions: &HashMap<String, Value>,
) -> Vec<Notification> {
    let version = |path: &str| versions.get(path).cloned().unwrap_or_default();
    let mut shown: HashMap<_, _> = found
        .into_iter()
        .map(|(path, diagnostics)| (path.clone(), (version(&path), diagnostics)))
        .collect();
    let gone = root
        .shown
        .iter()
        .filter(|(path, (_, old))| !old.is_empty() && !shown.contains_key(*path));
    let gone: Vec<_> = gone
        .map(|(path, _)| (path.clone(), (version(path), Vec::new())))
        .collect();
    shown.extend(gone);

    let messages = shown
        .iter()
        .filter(|(path, new)| root.shown.get(*path) != Some(new))
        .filter_map(|(path, (version, diagnostics))| {
            let mut parameters = json!({"uri": uri_of(path)?, "diagnostics": diagnostics});
            if !version.is_null() {
                parameters["version"] = version.clone();
            }
            Some(Notification::new(
                "textDocument/publishDiagnostics".to_owned(),
                parameters,
            ))
        })
        .collect();
    root.shown = shown;
    messages
}

/// A place together with what is needed to describe it.
struct View<'f> {
    file: &'f SourceFile,
    lines: &'f [usize],
    place: Place,
}

impl View<'_> {
    /// 0-based line of a byte offset.
    fn line(&self, offset: usize) -> usize {
        self.lines.partition_point(|start| *start <= offset) - 1
    }

    fn position(&self, offset: usize) -> Value {
        let line = self.line(offset);
        let character = self.file.text[self.lines[line]..offset]
            .encode_utf16()
            .count();
        json!({"line": line, "character": character})
    }

    /// The first line of the code. Marking all of a long duplicate would be too much.
    fn first_line(&self) -> Value {
        let Place { start, end, .. } = self.place;
        let start = self.file.code_start(start, end);
        let first = self.file.text[start..end]
            .lines()
            .next()
            .unwrap_or_default();
        json!({"start": self.position(start), "end": self.position(start + first.trim_end().len())})
    }

    /// First and last line, counted from 1.
    fn bounds(&self) -> (usize, usize) {
        let Place { start, end, .. } = self.place;
        (
            self.line(start) + 1,
            self.line(end.saturating_sub(1).max(start)) + 1,
        )
    }

    fn line_numbers(&self) -> String {
        match self.bounds() {
            (first, last) if first == last => format!("line {first}"),
            (first, last) => format!("lines {first}-{last}"),
        }
    }

    fn name(&self, root: &Path) -> String {
        let path = Path::new(&self.file.path);
        let path = path.strip_prefix(root).unwrap_or(path).display();
        match self.bounds() {
            (first, last) if first == last => format!("{path}:{first}"),
            (first, last) => format!("{path}:{first}-{last}"),
        }
    }
}
