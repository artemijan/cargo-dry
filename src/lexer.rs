//! Splits the arguments of unknown macros into tokens, grouped only by brackets.

use crate::tree::Element;

const OPERATORS: [&str; 24] = [
    "..=", "...", "<<=", ">>=", "->", "=>", "::", "..", "&&", "||", "<<", ">>", "-=", "+=", "*=",
    "/=", "%=", "^=", "&=", "|=", "<=", ">=", "==", "!=",
];

/// Elements of a bracketed token list; `start` is its position in the file.
pub(crate) fn token_tree(text: &str, start: usize) -> Vec<Element> {
    let mut stack: Vec<Vec<Element>> = vec![Vec::new()];
    let mut opened = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let (length, skip) = token(&text[at..]);
        let (from, token) = (start + at, &text[at..at + length]);
        at += length;
        if skip {
            continue;
        }
        if matches!(token, "(" | "[" | "{") {
            stack.push(Vec::new());
            opened.push(from);
        }
        push(
            &mut stack,
            Element::leaf("token", token, from, from + length),
        );
        if matches!(token, ")" | "]" | "}")
            && let (Some(open), Some(kids)) = (opened.pop(), stack.pop())
        {
            push(
                &mut stack,
                Element::inner("token_tree", open, from + length, kids),
            );
        }
    }
    while stack.len() > 1 {
        for element in stack.pop().unwrap_or_default() {
            push(&mut stack, element);
        }
    }
    let mut top = stack.pop().unwrap_or_default();
    if top.len() == 1 && !top[0].children.is_empty() {
        return top.remove(0).children;
    }
    top
}

fn push(stack: &mut [Vec<Element>], element: Element) {
    if let Some(top) = stack.last_mut() {
        top.push(element);
    }
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn word(text: &str) -> usize {
    text.find(|c| !is_word(c)).unwrap_or(text.len())
}

/// Length of the comments and attributes that `text` starts with, and of the space after them.
pub(crate) fn preamble(text: &str) -> usize {
    let mut at = 0;
    loop {
        let rest = &text[at..];
        if rest.is_empty() {
            return at;
        }
        let (length, skip) = token(rest);
        if skip {
            at += length;
        } else if let Some(length) = attribute(rest) {
            at += length;
        } else {
            return at;
        }
    }
}

fn attribute(text: &str) -> Option<usize> {
    if !text.starts_with("#[") {
        return None;
    }
    let (mut at, mut depth) = (1, 0);
    while at < text.len() {
        let (length, _) = token(&text[at..]);
        match &text[at..at + length] {
            "[" => depth += 1,
            "]" => depth -= 1,
            _ => {}
        }
        at += length;
        if depth == 0 {
            return Some(at);
        }
    }
    None
}

/// Length of the first token, and whether it is whitespace or a comment.
fn token(text: &str) -> (usize, bool) {
    let first = text.chars().next().unwrap_or(' ');
    if first.is_whitespace() {
        return (
            text.find(|c: char| !c.is_whitespace())
                .unwrap_or(text.len()),
            true,
        );
    }
    if text.starts_with("//") {
        return (text.find('\n').unwrap_or(text.len()), true);
    }
    if text.starts_with("/*")
        && let Some(end) = text[2..].find("*/")
    {
        return (end + 4, true);
    }
    let length = quoted(text)
        .or_else(|| character(text))
        .or_else(|| {
            let name = text.strip_prefix('\'')?;
            let start = name.chars().next()?;
            (is_word(start) && !start.is_numeric()).then(|| 1 + word(name))
        })
        .or_else(|| {
            let name = text
                .strip_prefix("r#")
                .filter(|n| n.starts_with(|c| is_word(c) && !c.is_numeric()));
            name.map(|n| 2 + word(n))
        })
        .or_else(|| first.is_ascii_digit().then(|| number(text)))
        .or_else(|| is_word(first).then(|| word(text)))
        .or_else(|| {
            OPERATORS
                .iter()
                .find(|op| text.starts_with(**op))
                .map(|op| op.len())
        })
        .unwrap_or(first.len_utf8());
    (length, false)
}

fn quoted(text: &str) -> Option<usize> {
    let rest = text.strip_prefix(['b', 'c']).unwrap_or(text);
    let prefix = text.len() - rest.len();
    if let Some(raw) = rest.strip_prefix('r') {
        let hashes = raw.len() - raw.trim_start_matches('#').len();
        if let Some(body) = raw[hashes..].strip_prefix('"') {
            let close = format!("\"{}", "#".repeat(hashes));
            return body
                .find(&close)
                .map(|end| prefix + 1 + hashes + 1 + end + close.len());
        }
    }
    let body = rest.strip_prefix('"')?;
    let mut escaped = false;
    for (i, c) in body.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '"' => return Some(prefix + 1 + i + 1),
            _ => {}
        }
    }
    None
}

fn character(text: &str) -> Option<usize> {
    let rest = text.strip_prefix('b').unwrap_or(text).strip_prefix('\'')?;
    let before = text.len() - rest.len();
    let inside = if let Some(escape) = rest.strip_prefix('\\') {
        1 + match escape.chars().next()? {
            'u' => escape.find('}')? + 1,
            'x' => 3,
            c => c.len_utf8(),
        }
    } else {
        rest.chars().next().filter(|&c| c != '\'')?.len_utf8()
    };
    rest.get(inside..)?
        .starts_with('\'')
        .then_some(before + inside + 1)
}

fn number(text: &str) -> usize {
    let whole = word(text);
    let Some(fraction) = text[whole..].strip_prefix('.') else {
        return whole;
    };
    match fraction.chars().next() {
        Some(c) if c.is_ascii_digit() => whole + 1 + word(fraction),
        Some(c) if c == '.' || is_word(c) => whole,
        _ => whole + 1,
    }
}
