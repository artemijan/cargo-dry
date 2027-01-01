//! Turns a tree-sitter tree into the element tree that duplicates are searched in.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::LazyLock;

use tree_sitter::{Language, Node as Ts, Parser};

use crate::lexer;

/// What a code block weighs on top of its tokens.
const BLOCK_EXTRA: usize = 3;
/// Elements that are never reported on their own: code blocks and plain lists.
const NOT_CANDIDATES: [&str; 10] = [
    "block",
    "arguments",
    "parameters",
    "closure_parameters",
    "type_arguments",
    "type_parameters",
    "where_clause",
    "match_arm",
    "match_pattern",
    "declaration_list",
];
const ATOMS: [&str; 7] = [
    "string_literal",
    "raw_string_literal",
    "char_literal",
    "lifetime",
    "label",
    "float_literal",
    "integer_literal",
];
/// Macros whose arguments are compared as expressions, where `name = value` is a named argument.
const FORMAT_MACROS: [&str; 12] = [
    "println",
    "print",
    "eprintln",
    "eprint",
    "format",
    "format_args",
    "write",
    "writeln",
    "panic",
    "todo",
    "unimplemented",
    "unreachable",
];
/// Other macros whose arguments are compared as expressions.
const EXPR_MACROS: [&str; 9] = [
    "vec",
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
    "concat",
    "env",
];
static LANGUAGE: LazyLock<Language> = LazyLock::new(|| tree_sitter_rust::LANGUAGE.into());
/// Stands in for a name that is not compared. Cannot occur in source text.
const ANONYMOUS: &str = "\0name";

/// Polynomial hash of a token sequence, modulo two primes' worth of independent bases.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct TokenHash([u64; 2]);

const PRIME: u64 = (1 << 61) - 1;
const BASES: [u64; 2] = [0x0F3D_5B79_A2C4_E6F8, 0x091B_2D3F_5172_8394];

fn mul(a: u64, b: u64) -> u64 {
    (u128::from(a) * u128::from(b) % u128::from(PRIME)) as u64
}

impl TokenHash {
    const EMPTY: Self = Self([0, 0]);
    const ONE: Self = Self([1, 1]);

    fn of(value: impl Hash) -> Self {
        Self([0u8, 1].map(|seed| {
            let mut hasher = DefaultHasher::new();
            (seed, &value).hash(&mut hasher);
            hasher.finish() % (PRIME - 1) + 1
        }))
    }

    fn zip(self, other: Self, f: impl Fn(u64, u64) -> u64) -> Self {
        Self([f(self.0[0], other.0[0]), f(self.0[1], other.0[1])])
    }
}

pub(crate) struct Element {
    pub kind: &'static str,
    pub start: usize,
    pub end: usize,
    /// Tokens without commas, plus the extra weight of code blocks.
    pub size: usize,
    pub hash: TokenHash,
    /// `BASES` to the power of the token count, for joining hashes.
    power: TokenHash,
    pub children: Vec<Element>,
    pub candidate: bool,
    /// Marked with a `dry:ignore` comment: neither it nor anything inside is reported.
    pub ignored: bool,
}

impl Element {
    pub(crate) fn leaf(kind: &'static str, text: &str, start: usize, end: usize) -> Self {
        let comma = text == ",";
        Self {
            kind,
            start,
            end,
            size: usize::from(!comma),
            hash: if comma {
                TokenHash::EMPTY
            } else {
                TokenHash::of(text)
            },
            power: if comma {
                TokenHash::ONE
            } else {
                TokenHash(BASES)
            },
            children: Vec::new(),
            candidate: false,
            ignored: false,
        }
    }

    pub(crate) fn inner(kind: &'static str, start: usize, end: usize, children: Vec<Self>) -> Self {
        let mut size = if kind == "block" { BLOCK_EXTRA } else { 0 };
        let (mut hash, mut power) = (TokenHash::EMPTY, TokenHash::ONE);
        for child in &children {
            size += child.size;
            hash = hash
                .zip(child.power, mul)
                .zip(child.hash, |a, b| (a + b) % PRIME);
            power = power.zip(child.power, mul);
        }
        let candidate = !NOT_CANDIDATES.contains(&kind);
        Self {
            kind,
            start,
            end,
            size,
            hash,
            power,
            children,
            candidate,
            ignored: false,
        }
    }

    /// `a + b` equals `b + a`, and `a > b` equals `b < a`. Longer chains are not reordered.
    fn binary(kind: &'static str, start: usize, end: usize, children: Vec<Self>, op: &str) -> Self {
        let mut element = Self::inner(kind, start, end, children);
        let sides = (element.children.first(), element.children.last());
        let (Some(left), Some(right)) = sides else {
            return element;
        };
        let (left, right) = (left.hash, right.hash);
        element.hash = TokenHash::of(match op {
            ">" => ("<", right, left),
            ">=" => ("<=", right, left),
            "+" | "*" | "&&" | "||" | "==" | "!=" => (op, left.min(right), left.max(right)),
            _ => (op, left, right),
        });
        element
    }
}

/// A parsed source file.
pub struct SourceFile {
    pub path: String,
    pub text: String,
    /// The parser had to guess somewhere, so results in this file are less reliable.
    pub has_errors: bool,
    pub(crate) root: Element,
}

impl SourceFile {
    #[must_use]
    pub fn parse(path: String, text: String) -> Self {
        let tree = parse(&text);
        let root = Builder {
            src: &text,
            offset: 0,
        }
        .build(tree.root_node());
        Self {
            path,
            has_errors: tree.root_node().has_error(),
            root,
            text,
        }
    }

    /// Forgets elements smaller than `min_size`, which are most of them, to save memory.
    pub(crate) fn prune(&mut self, min_size: usize) {
        let mut stack = vec![&mut self.root];
        while let Some(element) = stack.pop() {
            element.children.retain(|child| child.size >= min_size);
            element.children.shrink_to_fit();
            stack.extend(&mut element.children);
        }
    }

    /// Where the code of an element starts, after its doc comments and attributes.
    pub(crate) fn code_start(&self, start: usize, end: usize) -> usize {
        let code = start + lexer::preamble(&self.text[start..end]);
        if code < end { code } else { start }
    }

    /// Whether the element at a byte offset is marked with `dry:ignore`, or is inside one that is.
    pub(crate) fn is_ignored_at(&self, offset: usize) -> bool {
        let mut stack = vec![&self.root];
        while let Some(element) = stack.pop() {
            if element.start <= offset && offset < element.end {
                if element.ignored {
                    return true;
                }
                stack.extend(&element.children);
            }
        }
        false
    }

    /// 1-based line of a byte offset.
    #[must_use]
    pub fn line(&self, offset: usize) -> usize {
        self.text.as_bytes()[..offset]
            .iter()
            .filter(|&&b| b == b'\n')
            .count()
            + 1
    }
}

fn parse(text: &str) -> tree_sitter::Tree {
    let mut parser = Parser::new();
    parser
        .set_language(&LANGUAGE)
        .expect("the grammar is built for this version of tree-sitter");
    parser
        .parse(text, None)
        .expect("parsing has no timeout and is never cancelled")
}

/// The kind of a node, independent of the lifetime of its tree.
fn kind_of(node: Ts) -> &'static str {
    LANGUAGE.node_kind_for_id(node.kind_id()).unwrap_or("ERROR")
}

fn children<'t>(node: Ts<'t>) -> Vec<Ts<'t>> {
    node.children(&mut node.walk()).collect()
}

fn is_comment(node: &Ts) -> bool {
    matches!(node.kind(), "line_comment" | "block_comment")
}

fn is_outer_doc(text: &str) -> bool {
    (text.starts_with("///") && !text.starts_with("////"))
        || (text.starts_with("/**") && !text.starts_with("/***") && !text.starts_with("/**/"))
}

/// Whether a comment is `// dry:ignore`, alone on its line, with an optional reason after a colon.
fn is_ignore(src: &str, comment: Ts) -> bool {
    let line_start = src[..comment.start_byte()].rfind('\n').map_or(0, |i| i + 1);
    src[comment.byte_range()]
        .strip_prefix("//")
        .and_then(|text| text.trim().strip_prefix("dry:ignore"))
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(':'))
        && src[line_start..comment.start_byte()].trim().is_empty()
}

fn is_field(parent: Ts, name: &str, node: Ts) -> bool {
    parent.child_by_field_name(name) == Some(node)
}

/// Whether the name of an identifier is ignored: it is a binding, or the last segment of a path
/// used as a value.
fn is_anonymous(identifier: Ts) -> bool {
    let mut node = identifier;
    let Some(mut parent) = node.parent() else {
        return false;
    };
    if node.kind() == "shorthand_field_identifier" {
        return parent.kind() == "field_pattern";
    }
    if node.kind() != "identifier" {
        return false;
    }
    let scoped = parent.kind() == "scoped_identifier";
    if scoped {
        if !is_field(parent, "name", node) {
            return false;
        }
        node = parent;
        let Some(up) = node.parent() else {
            return false;
        };
        parent = up;
    }
    if parent.kind() == "generic_function" {
        node = parent;
        let Some(up) = node.parent() else {
            return false;
        };
        parent = up;
    }
    match parent.kind() {
        "call_expression" => !is_field(parent, "function", node),
        "tuple_struct_pattern" | "struct_pattern" => !is_field(parent, "type", node),
        "visibility_modifier" => !scoped,
        "function_item"
        | "function_signature_item"
        | "const_item"
        | "static_item"
        | "mod_item"
        | "enum_variant"
        | "macro_invocation"
        | "macro_definition"
        | "attribute"
        | "use_declaration"
        | "use_list"
        | "scoped_use_list"
        | "use_as_clause"
        | "use_wildcard"
        | "extern_crate_declaration"
        | "shorthand_field_initializer"
        | "token_tree"
        | "meta_item"
        | "const_parameter"
        | "scoped_identifier"
        | "scoped_type_identifier"
        | "label" => false,
        _ => true,
    }
}

/// Builds elements from nodes over `src`, which starts `offset` bytes into the file.
struct Builder<'s> {
    src: &'s str,
    offset: isize,
}

impl Builder<'_> {
    fn at(&self, position: usize) -> usize {
        position.strict_add_signed(self.offset)
    }

    fn text(&self, node: Ts) -> &str {
        &self.src[node.byte_range()]
    }

    fn build(&self, node: Ts) -> Element {
        let kind = kind_of(node);
        let (start, end) = (self.at(node.start_byte()), self.at(node.end_byte()));
        if kind == "token_tree" {
            return Element::inner(kind, start, end, lexer::token_tree(self.text(node), start));
        }
        if ATOMS.contains(&kind) || node.child_count() == 0 {
            let text = if is_anonymous(node) {
                ANONYMOUS
            } else {
                self.text(node)
            };
            return Element::leaf(kind, text, start, end);
        }
        if kind == "macro_invocation" {
            return self.macro_call(node);
        }
        if kind == "call_expression"
            && let Some(call) = self.method_call(node)
        {
            return call;
        }

        let mut kids = self.children(node);
        let position = |kids: &[Element], kind: &str| kids.iter().position(|k| k.kind == kind);
        match kind {
            // `pattern if condition`: the guard is an element of its own.
            "match_pattern" => {
                if let Some(i) = position(&kids, "if") {
                    group(&mut kids, "guard", i, end_index(i, usize::MAX));
                }
            }
            "function_item"
            | "function_signature_item"
            | "function_type"
            | "closure_expression" => {
                if let Some(i) = position(&kids, "->") {
                    group(&mut kids, "return_type", i, end_index(i, 2));
                }
            }
            "binary_expression" if kids.len() == 3 => {
                let op = kids[1].kind;
                return Element::binary(kind, start, end, kids, op);
            }
            // `a && let b = c && d` is flat in tree-sitter, but is left-nested like other chains.
            "let_chain" => {
                let mut kids = kids.into_iter();
                let Some(mut left) = kids.next() else {
                    return Element::inner(kind, start, end, Vec::new());
                };
                while let (Some(op), Some(right)) = (kids.next(), kids.next()) {
                    let end = right.end;
                    left = Element::binary(
                        "binary_expression",
                        start,
                        end,
                        vec![left, op, right],
                        "&&",
                    );
                }
                return left;
            }
            // `A | B | C` is nested in tree-sitter, but is one flat list.
            "or_pattern" => {
                kids = kids
                    .into_iter()
                    .flat_map(|k| {
                        if k.kind == "or_pattern" {
                            k.children
                        } else {
                            vec![k]
                        }
                    })
                    .collect();
            }
            "macro_definition" => {
                let open = kids.iter().position(|k| matches!(k.kind, "(" | "{" | "["));
                let close = kids.iter().rposition(|k| matches!(k.kind, ")" | "}" | "]"));
                if let (Some(i), Some(j)) = (open, close)
                    && j > i
                {
                    group(&mut kids, "macro_body", i, j + 1);
                }
            }
            _ => {}
        }
        Element::inner(kind, start, end, kids)
    }

    /// Child elements, with attributes and doc comments moved into the element they belong to.
    fn children(&self, node: Ts) -> Vec<Element> {
        let mut kids: Vec<Element> = Vec::new();
        let mut attributes = Vec::new();
        let mut start = None;
        let mut ignored = false;
        for child in children(node) {
            if is_comment(&child) {
                ignored |= is_ignore(self.src, child);
                if is_outer_doc(self.text(child)) {
                    start = start.or(Some(self.at(child.start_byte())));
                }
                continue;
            }
            let mut kid = self.build(child);
            if kid.end <= kid.start {
                continue;
            }
            if child.kind() == "attribute_item" {
                start = start.or(Some(kid.start));
                attributes.push(kid);
                continue;
            }
            // `match x {};` is one statement.
            if child.kind() == "empty_statement"
                && kids.last().is_some_and(|k| {
                    k.kind == "expression_statement"
                        && k.children.last().is_some_and(|c| c.kind != ";")
                })
                && let Some(mut statement) = kids.pop()
            {
                let end = kid.end;
                statement.children.push(kid);
                let ignored = statement.ignored;
                let merged =
                    Element::inner(statement.kind, statement.start, end, statement.children);
                kids.push(Element { ignored, ..merged });
                continue;
            }
            if child.is_named() {
                if let Some(start) = start.take() {
                    let (kind, end) = (kid.kind, kid.end);
                    let own = if kid.children.is_empty() {
                        vec![kid]
                    } else {
                        kid.children
                    };
                    attributes.extend(own);
                    kid = Element::inner(kind, start, end, std::mem::take(&mut attributes));
                }
                attributes.clear();
                kid.ignored = std::mem::take(&mut ignored);
            }
            kids.push(kid);
        }
        kids.append(&mut attributes);
        kids
    }

    /// `receiver.name::<T>(args)` is the receiver, a dot, and one call element.
    fn method_call(&self, node: Ts) -> Option<Element> {
        let mut function = node.child(0)?;
        let arguments = node.child_by_field_name("arguments")?;
        let mut generics = Vec::new();
        if function.kind() == "generic_function" {
            let parts = children(function);
            generics = parts[1..]
                .iter()
                .filter(|c| !is_comment(c))
                .map(|&c| self.build(c))
                .collect();
            function = parts[0];
        }
        if function.kind() != "field_expression" {
            return None;
        }
        let mut kids: Vec<_> = children(function)
            .into_iter()
            .filter(|c| !is_comment(c))
            .map(|c| self.build(c))
            .collect();
        let name = kids.pop()?;
        let (start, end) = (name.start, self.at(node.end_byte()));
        let mut call = vec![name];
        call.append(&mut generics);
        call.push(self.build(arguments));
        kids.push(Element::inner("method_call", start, end, call));
        Some(Element::inner(
            "method_call_expression",
            self.at(node.start_byte()),
            end,
            kids,
        ))
    }

    fn macro_call(&self, node: Ts) -> Element {
        let mut kids = Vec::new();
        let mut arguments = None;
        for child in children(node) {
            if child.kind() == "token_tree" {
                arguments = Some(child);
            } else if !is_comment(&child) {
                kids.push(self.build(child));
            }
        }
        if let Some(arguments) = arguments {
            let path = node
                .child_by_field_name("macro")
                .map_or("", |n| self.text(n));
            let name = path.rsplit("::").next().unwrap_or(path).trim();
            let parsed =
                macro_arguments(name, self.text(arguments), self.at(arguments.start_byte()));
            kids.push(parsed.unwrap_or_else(|| self.build(arguments)));
        }
        Element::inner(
            kind_of(node),
            self.at(node.start_byte()),
            self.at(node.end_byte()),
            kids,
        )
    }
}

/// Arguments of a well-known macro as expressions. `None` if they have to be compared as tokens.
fn macro_arguments(name: &str, text: &str, start: usize) -> Option<Element> {
    let format = FORMAT_MACROS.contains(&name);
    if !format && !EXPR_MACROS.contains(&name) {
        return None;
    }
    let body = text.get(1..text.len().checked_sub(1)?)?;
    let array = name == "vec";
    let (prefix, suffix) = if array {
        ("fn x(){[", "]}")
    } else {
        ("fn x(){x(", ")}")
    };
    let src = format!("{prefix}{body}{suffix}");
    let tree = parse(&src);
    if tree.root_node().has_error() {
        return None;
    }
    let mut list = tree
        .root_node()
        .child(0)?
        .child_by_field_name("body")?
        .named_child(0)?;
    if list.kind() == "expression_statement" {
        list = list.child(0)?;
    }
    if !array {
        list = list.child_by_field_name("arguments")?;
    }

    let end = start + text.len();
    let offset = (start + 1).cast_signed() - prefix.len().cast_signed();
    let builder = Builder { src: &src, offset };
    let parts = children(list);
    let mut kids = vec![Element::leaf("open", &text[..1], start, start + 1)];
    for &part in parts.get(1..parts.len().checked_sub(1)?)? {
        if is_comment(&part) {
            continue;
        }
        let mut kid = builder.build(part);
        if format
            && part.kind() == "assignment_expression"
            && let Some(key) = part.child(0).filter(|k| k.kind() == "identifier")
        {
            let (start, end) = (kid.start, kid.end);
            kid.children[0] =
                Element::leaf("identifier", builder.text(key), start, kid.children[0].end);
            kid = Element::inner("format_argument", start, end, kid.children);
        }
        kids.push(kid);
    }
    kids.push(Element::leaf(
        "close",
        &text[text.len() - 1..],
        end - 1,
        end,
    ));
    Some(Element::inner("arguments", start, end, kids))
}

fn end_index(start: usize, count: usize) -> usize {
    start.saturating_add(count)
}

/// Wraps `kids[from..to]` in a new element; `to` may lie past the end.
fn group(kids: &mut Vec<Element>, kind: &'static str, from: usize, to: usize) {
    let to = to.min(kids.len());
    let rest = kids.split_off(to);
    let inside = kids.split_off(from);
    if let (Some(first), Some(last)) = (inside.first(), inside.last()) {
        let (start, end) = (first.start, last.end);
        kids.push(Element::inner(kind, start, end, inside));
    }
    kids.extend(rest);
}
