//! Talks to the language server as an editor does.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

const PATIENCE: Duration = Duration::from_secs(20);
/// Longer than the server waits before it starts a check.
const SILENCE: Duration = Duration::from_millis(1500);

fn numbers(first: u32) -> String {
    (first..first + 40)
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

fn function(name: &str) -> String {
    format!("fn {name}() {{\n    let a = [{}];\n}}\n", numbers(1))
}

struct Editor {
    root: PathBuf,
    server: Child,
    input: ChildStdin,
    messages: Receiver<Value>,
    /// The latest diagnostics by file name.
    shown: HashMap<String, Value>,
    next_id: i64,
}

impl Editor {
    fn open(name: &str, files: &[(&str, &str)]) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("lsp")
            .join(name);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        for (path, text) in files {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        let mut server = Command::new(env!("CARGO_BIN_EXE_cargo-dry"))
            .args(["dry", "--lsp"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let input = server.stdin.take().unwrap();
        let mut output = BufReader::new(server.stdout.take().unwrap());
        let (sender, messages) = channel();
        thread::spawn(move || {
            while let Some(message) = read(&mut output) {
                if sender.send(message).is_err() {
                    break;
                }
            }
        });
        let mut editor = Self {
            root,
            server,
            input,
            messages,
            shown: HashMap::new(),
            next_id: 0,
        };
        let capabilities = json!({
            "textDocument": {"publishDiagnostics": {"relatedInformation": true}},
            "workspace": {"didChangeWatchedFiles": {"dynamicRegistration": true}},
        });
        let folders = json!([{"uri": editor.uri(""), "name": name}]);
        let result = editor.request(
            "initialize",
            json!({"processId": null, "capabilities": capabilities, "workspaceFolders": folders}),
        );
        assert_eq!(result["serverInfo"]["name"], "cargo-dry");
        editor.notify("initialized", json!({}));
        editor
    }

    fn uri(&self, path: &str) -> String {
        url::Url::from_file_path(self.root.join(path))
            .unwrap()
            .into()
    }

    fn write(&mut self, message: &Value) {
        let text = message.to_string();
        write!(self.input, "Content-Length: {}\r\n\r\n{text}", text.len()).unwrap();
        self.input.flush().unwrap();
    }

    fn notify(&mut self, method: &str, parameters: Value) {
        self.write(&json!({"jsonrpc": "2.0", "method": method, "params": parameters}));
    }

    fn request(&mut self, method: &str, parameters: Value) -> Value {
        self.next_id += 1;
        let id = self.next_id;
        self.write(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": parameters}));
        self.wait(|message| (message["id"] == id).then(|| message["result"].clone()))
    }

    /// Takes messages until `wanted` returns something.
    fn wait<T>(&mut self, wanted: impl Fn(&Value) -> Option<T>) -> T {
        loop {
            let message = self
                .messages
                .recv_timeout(PATIENCE)
                .expect("an answer in time");
            self.remember(&message);
            if let Some(found) = wanted(&message) {
                return found;
            }
        }
    }

    fn remember(&mut self, message: &Value) {
        if message["method"] == "textDocument/publishDiagnostics" {
            let uri = message["params"]["uri"].as_str().unwrap();
            let name = uri.rsplit('/').next().unwrap().to_owned();
            self.shown
                .insert(name, message["params"]["diagnostics"].clone());
        }
    }

    /// Waits until the editor shows this many diagnostics in each file.
    fn expect(&mut self, counts: &[(&str, usize)]) {
        let count = |shown: &HashMap<String, Value>, name: &str| {
            shown
                .get(name)
                .map_or(0, |diagnostics| diagnostics.as_array().unwrap().len())
        };
        while counts
            .iter()
            .any(|(name, wanted)| count(&self.shown, name) != *wanted)
        {
            let message = self.messages.recv_timeout(PATIENCE);
            let message =
                message.unwrap_or_else(|_| panic!("wanted {counts:?}, shown {:#?}", self.shown));
            self.remember(&message);
        }
    }

    fn expect_silence(&mut self) {
        if let Ok(message) = self.messages.recv_timeout(SILENCE) {
            panic!("unexpected {message:#}");
        }
    }

    fn did_open(&mut self, path: &str) {
        let text = std::fs::read_to_string(self.root.join(path)).unwrap();
        let document =
            json!({"uri": self.uri(path), "languageId": "rust", "version": 1, "text": text});
        self.notify("textDocument/didOpen", json!({"textDocument": document}));
    }

    fn did_change(&mut self, path: &str, version: i32, text: &str) {
        let document = json!({"uri": self.uri(path), "version": version});
        let changes = json!([{"text": text}]);
        self.notify(
            "textDocument/didChange",
            json!({"textDocument": document, "contentChanges": changes}),
        );
    }

    fn save(&mut self, path: &str, text: &str) {
        std::fs::write(self.root.join(path), text).unwrap();
        self.did_save(path);
    }

    fn did_save(&mut self, path: &str) {
        self.notify(
            "textDocument/didSave",
            json!({"textDocument": {"uri": self.uri(path)}}),
        );
    }

    fn code_actions(&mut self, path: &str) -> Vec<Value> {
        let diagnostics = self.shown[path.rsplit('/').next().unwrap()].clone();
        let parameters = json!({
            "textDocument": {"uri": self.uri(path)},
            "range": diagnostics[0]["range"],
            "context": {"diagnostics": diagnostics},
        });
        self.request("textDocument/codeAction", parameters)
            .as_array()
            .unwrap()
            .clone()
    }

    fn close(mut self) {
        self.request("shutdown", Value::Null);
        self.notify("exit", Value::Null);
        assert!(self.server.wait().unwrap().success());
    }
}

impl Drop for Editor {
    fn drop(&mut self) {
        let _ = self.server.kill();
        let _ = self.server.wait();
    }
}

fn read(output: &mut impl BufRead) -> Option<Value> {
    let mut length = 0;
    loop {
        let mut line = String::new();
        if output.read_line(&mut line).ok()? == 0 {
            return None;
        }
        match line.trim().split_once(": ") {
            Some(("Content-Length", value)) => length = value.parse().ok()?,
            Some(_) => {}
            None => break,
        }
    }
    let mut body = vec![0; length];
    output.read_exact(&mut body).ok()?;
    serde_json::from_slice(&body).ok()
}

fn range(line: usize, from: usize, to: usize) -> Value {
    json!({"start": {"line": line, "character": from}, "end": {"line": line, "character": to}})
}

#[test]
fn shows_duplicates_of_the_whole_project() {
    let documented = format!(
        "\n/// Docs.\n#[inline]\n{}",
        function("b").replace("fn b", "pub fn b")
    );
    let mut editor = Editor::open(
        "project",
        &[("src/a.rs", &function("a")), ("src/b.rs", &documented)],
    );
    editor.expect(&[("a.rs", 1), ("b.rs", 1)]);
    let statement = format!("let a = [{}];", numbers(1));
    let a = &editor.shown["a.rs"][0];
    assert_eq!(a["range"], range(1, 4, 4 + statement.len()));
    assert_eq!(a["message"], "Duplicated code (line 2), also in src/b.rs:5");
    assert_eq!(
        (&a["severity"], &a["source"]),
        (&json!(3), &json!("cargo-dry"))
    );
    let related = &a["relatedInformation"][0];
    assert_eq!(related["location"]["uri"], editor.uri("src/b.rs"));
    assert_eq!(
        related["location"]["range"],
        range(4, 4, 4 + statement.len())
    );
    editor.close();
}

#[test]
fn marks_the_first_line_of_the_code() {
    // The same name in two modules makes the whole function a duplicate, with docs and attributes.
    let code = format!("/// Docs.\n#[inline]\n{}", function("same"));
    let wide = format!("/* \u{1F600} */ {}", function("same"));
    let mut editor = Editor::open(
        "first_line",
        &[("a.rs", &code), ("b.rs", &format!("{code}fn b() {{}}\n"))],
    );
    editor.expect(&[("a.rs", 1), ("b.rs", 1)]);
    assert_eq!(
        editor.shown["b.rs"][0]["range"],
        range(2, 0, "fn same() {".len())
    );
    assert_eq!(
        editor.shown["a.rs"][0]["message"],
        "Duplicated code (lines 1-5), also in b.rs:1-5"
    );
    assert_eq!(
        editor.shown["b.rs"][0]["message"],
        "Duplicated code (lines 1-5), also in a.rs:1-5"
    );

    // Columns are counted in UTF-16 units: the emoji takes two.
    let wide = [wide.as_str(), "fn a() {}\n"].concat();
    std::fs::write(
        editor.root.join("b.rs"),
        code.replace("/// Docs.\n#[inline]\n", "") + "fn b() {}\n",
    )
    .unwrap();
    editor.save("a.rs", &wide);
    editor.wait(|message| {
        let diagnostics = &message["params"]["diagnostics"];
        (diagnostics[0]["range"] == range(0, 9, 9 + "fn same() {".len())).then_some(())
    });
}

#[test]
fn checks_again_on_save_and_on_changes_from_outside() {
    let mut editor = Editor::open(
        "save",
        &[("a.rs", &function("a")), ("b.rs", &function("b"))],
    );
    editor.expect(&[("a.rs", 1), ("b.rs", 1)]);
    editor.save("b.rs", "fn b() {}\n");
    editor.expect(&[("a.rs", 0), ("b.rs", 0)]);

    std::fs::write(editor.root.join("c.rs"), function("c")).unwrap();
    let change = json!({"uri": editor.uri("c.rs"), "type": 1});
    editor.notify(
        "workspace/didChangeWatchedFiles",
        json!({"changes": [change]}),
    );
    editor.expect(&[("a.rs", 1), ("c.rs", 1)]);

    // Build output does not cause a check.
    std::fs::remove_file(editor.root.join("c.rs")).unwrap();
    let change = json!({"uri": editor.uri("target/debug/out.rs"), "type": 1});
    editor.notify(
        "workspace/didChangeWatchedFiles",
        json!({"changes": [change]}),
    );
    editor.expect_silence();
}

#[test]
fn positions_fit_the_unsaved_text() {
    let mut editor = Editor::open(
        "unsaved",
        &[("a.rs", &function("a")), ("b.rs", &function("b"))],
    );
    editor.expect(&[("a.rs", 1), ("b.rs", 1)]);
    editor.did_open("a.rs");
    editor.did_change("a.rs", 2, &format!("\n\n{}", function("a")));
    editor.expect_silence();
    editor.did_save("b.rs");
    let (version, line) = editor.wait(|message| {
        let parameters = &message["params"];
        let uri = parameters["uri"].as_str()?;
        uri.ends_with("/a.rs").then(|| {
            (
                parameters["version"].clone(),
                parameters["diagnostics"][0]["range"]["start"]["line"].clone(),
            )
        })
    });
    assert_eq!((version, line), (json!(2), json!(3)));

    // Closing without saving goes back to the file on disk.
    let document = json!({"uri": editor.uri("a.rs")});
    editor.notify("textDocument/didClose", json!({"textDocument": document}));
    editor.wait(|message| {
        (message["params"]["diagnostics"][0]["range"]["start"]["line"] == 1
            && message["params"]["uri"].as_str()?.ends_with("/a.rs"))
        .then_some(())
    });
}

#[test]
fn the_quick_fix_keeps_a_duplicate() {
    let mut editor = Editor::open(
        "quick_fix",
        &[("a.rs", &function("a")), ("b.rs", &function("b"))],
    );
    editor.expect(&[("a.rs", 1), ("b.rs", 1)]);
    editor.did_open("a.rs");
    let actions = editor.code_actions("a.rs");
    assert_eq!(actions.len(), 1);
    let edit = &actions[0]["edit"]["changes"][editor.uri("a.rs")][0];
    assert_eq!(edit["range"], range(1, 0, 0));
    assert_eq!(edit["newText"], "    // dry:ignore\n");

    let fixed = function("a").replace("    let", "    // dry:ignore\n    let");
    editor.did_change("a.rs", 2, &fixed);
    editor.save("a.rs", &fixed);
    editor.expect(&[("a.rs", 0), ("b.rs", 0)]);
}

#[test]
fn the_quick_fix_is_not_offered_where_it_has_no_effect() {
    let code = |name: &str, condition: u32| {
        let block = format!(
            "        let a = [{}];\n        let b = [{}];\n",
            numbers(1),
            numbers(60)
        );
        format!(
            "fn {name}() {{\n    if p({condition}) {{\n        q({condition});\n    }} else {{\n{block}    }}\n}}\n"
        )
    };
    let mut editor = Editor::open(
        "no_fix",
        &[("a.rs", &code("a", 1)), ("b.rs", &code("b", 2))],
    );
    editor.expect(&[("a.rs", 1), ("b.rs", 1)]);
    assert_eq!(editor.shown["a.rs"][0]["range"], range(3, 6, 12));
    editor.did_open("a.rs");
    assert_eq!(editor.code_actions("a.rs"), Vec::<Value>::new());
}

#[test]
fn uses_the_settings_and_reports_mistakes_in_them() {
    let files = [
        ("a.rs", function("a")),
        ("b.rs", function("b")),
        ("gen/c.rs", function("c")),
        (
            "Cargo.toml",
            "[package.metadata.dry]\nseverity = \"hint\"\nexclude = [\"gen\"]\n".to_owned(),
        ),
    ];
    let files: Vec<_> = files
        .iter()
        .map(|(path, text)| (*path, text.as_str()))
        .collect();
    let mut editor = Editor::open("settings", &files);
    editor.expect(&[("a.rs", 1), ("b.rs", 1)]);
    assert_eq!(editor.shown["a.rs"][0]["severity"], 4);
    assert_eq!(
        editor.shown["a.rs"][0]["relatedInformation"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    // A smaller minimum finds what was too small before.
    editor.save("a.rs", "fn a() { one(1, 2, 3, 4, 5, 6, 7, 8, 9); }\n");
    editor.save("b.rs", "fn b() { one(1, 2, 3, 4, 5, 6, 7, 8, 9); }\n");
    editor.expect(&[("a.rs", 0), ("b.rs", 0)]);
    editor.save(
        "Cargo.toml",
        "[package.metadata.dry]\nmin-size = 10\nexclude = [\"gen\"]\n",
    );
    editor.expect(&[("a.rs", 1), ("b.rs", 1)]);

    editor.save(
        "Cargo.toml",
        "[package.metadata.dry]\nseverity = \"loud\"\n",
    );
    let problem = editor.wait(|message| {
        (message["method"] == "window/showMessage")
            .then(|| message["params"]["message"].as_str().unwrap().to_owned())
    });
    assert!(problem.contains("unknown variant `loud`"), "{problem}");
    // The same problem is reported once.
    editor.did_save("a.rs");
    editor.expect_silence();
}

#[test]
fn ends_when_the_editor_is_gone() {
    let editor = Editor::open("gone", &[("a.rs", &function("a"))]);
    let Editor { ref root, .. } = editor;
    assert!(root.exists());
    let mut server = Command::new(env!("CARGO_BIN_EXE_cargo-dry"))
        .arg("--lsp")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    for _ in 0..200 {
        if server.try_wait().unwrap().is_some() {
            return;
        }
        thread::sleep(Duration::from_millis(50));
    }
    server.kill().unwrap();
    panic!("the server is still running");
}
