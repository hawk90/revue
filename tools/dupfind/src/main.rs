//! Lists duplicate logic in library code (#1833).
//!
//! Every function body is parsed with `syn` and turned into a token list in
//! which identifiers and literals are each one token, and keywords and
//! punctuation are kept. Renamed copies therefore match. Test code
//! (`#[test]`, `#[cfg(test)]`, `tests.rs`, `*_tests.rs`, `tests/`) is left
//! out: test functions look alike by design.
//!
//! Three kinds of candidates are printed:
//! - whole functions with the same token list;
//! - near-miss functions: the Jaccard similarity of their token 8-grams;
//! - shared blocks: a run of tokens found in two functions, or twice in one.
//!
//! Bodies with no `let`, `if`, loop, `?` or method call are tagged `data`
//! (tables, presets, `match` arms to literals); the rest are `logic`.
//!
//! ```text
//! cargo run --release --manifest-path tools/dupfind/Cargo.toml -- src
//!     [--whole 40] [--near-tokens 60] [--near 0.7] [--block 60]
//! ```
//! These are candidates for a reader, not findings.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use syn::visit::Visit;

/// One function body.
struct Func {
    file: String,
    name: String,
    start: usize,
    end: usize,
    tokens: Vec<&'static str>,
    /// The source line of each token
    lines: Vec<usize>,
}

impl Func {
    fn at(&self) -> String {
        format!("{}:{}-{} {}", self.file, self.start, self.end, self.name)
    }

    fn block_at(&self, from: usize, len: usize) -> String {
        let (a, b) = (self.lines[from], self.lines[from + len - 1]);
        format!("{}:{}-{} {}", self.file, a, b, self.name)
    }
}

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "false",
    "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
    "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe",
    "use", "where", "while", "Some", "None", "Ok", "Err",
];
const PUNCT: &[&str] = &[
    "!", "#", "$", "%", "&", "'", "*", "+", ",", "-", ".", "/", ":", ";", "<", "=", ">", "?", "@",
    "^", "|", "~",
];

fn is_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| {
        if a.path().is_ident("test") {
            return true;
        }
        a.path().is_ident("cfg")
            && a.meta
                .to_token_stream()
                .into_iter()
                .any(|t| mentions_test(&t))
    })
}

fn mentions_test(t: &TokenTree) -> bool {
    match t {
        TokenTree::Ident(i) => i == "test",
        TokenTree::Group(g) => g.stream().into_iter().any(|t| mentions_test(&t)),
        _ => false,
    }
}

fn normalize(ts: TokenStream, tokens: &mut Vec<&'static str>, lines: &mut Vec<usize>) {
    for t in ts {
        let line = t.span().start().line;
        match t {
            TokenTree::Ident(i) => {
                let s = i.to_string();
                tokens.push(KEYWORDS.iter().find(|k| **k == s).copied().unwrap_or("I"));
            }
            TokenTree::Literal(_) => tokens.push("L"),
            TokenTree::Punct(p) => {
                let c = p.as_char().to_string();
                tokens.push(PUNCT.iter().find(|k| **k == c).copied().unwrap_or("P"));
            }
            TokenTree::Group(g) => {
                let (open, close) = match g.delimiter() {
                    Delimiter::Brace => ("{", "}"),
                    Delimiter::Bracket => ("[", "]"),
                    Delimiter::Parenthesis => ("(", ")"),
                    Delimiter::None => ("", ""),
                };
                tokens.push(open);
                lines.push(line);
                normalize(g.stream(), tokens, lines);
                tokens.push(close);
                lines.push(g.span_close().start().line);
                continue;
            }
        }
        lines.push(line);
    }
}

struct Collect<'a> {
    file: &'a str,
    funcs: &'a mut Vec<Func>,
    self_ty: String,
}

impl Collect<'_> {
    fn push(&mut self, name: String, sig: &syn::Signature, block: &syn::Block) {
        let (mut tokens, mut lines) = (Vec::new(), Vec::new());
        normalize(block.to_token_stream(), &mut tokens, &mut lines);
        self.funcs.push(Func {
            file: self.file.to_string(),
            name,
            start: sig.fn_token.span.start().line,
            end: block.brace_token.span.close().end().line,
            tokens,
            lines,
        });
    }
}

impl<'ast> Visit<'ast> for Collect<'_> {
    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        if !is_test(&m.attrs) {
            syn::visit::visit_item_mod(self, m);
        }
    }

    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        if !is_test(&f.attrs) {
            self.push(f.sig.ident.to_string(), &f.sig, &f.block);
        }
    }

    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        if is_test(&i.attrs) {
            return;
        }
        let ty = i.self_ty.to_token_stream().to_string().replace(' ', "");
        let outer = std::mem::replace(&mut self.self_ty, ty);
        syn::visit::visit_item_impl(self, i);
        self.self_ty = outer;
    }

    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        if !is_test(&f.attrs) {
            let name = format!("{}::{}", self.self_ty, f.sig.ident);
            self.push(name, &f.sig, &f.block);
        }
    }

    fn visit_trait_item_fn(&mut self, f: &'ast syn::TraitItemFn) {
        if let (Some(block), false) = (&f.default, is_test(&f.attrs)) {
            self.push(f.sig.ident.to_string(), &f.sig, block);
        }
    }
}

fn kind(tokens: &[&str]) -> &'static str {
    let control = tokens
        .iter()
        .any(|t| matches!(*t, "let" | "if" | "for" | "while" | "loop" | "?"));
    let method_call = tokens.windows(3).any(|w| w == [".", "I", "("]);
    if control || method_call {
        "logic"
    } else {
        "data"
    }
}

fn hash<T: Hash + ?Sized>(t: &T) -> u64 {
    let mut h = DefaultHasher::new();
    t.hash(&mut h);
    h.finish()
}

struct Options {
    roots: Vec<String>,
    whole: usize,
    near_tokens: usize,
    near: f64,
    block: usize,
}

fn options() -> Options {
    let mut o = Options {
        roots: Vec::new(),
        whole: 40,
        near_tokens: 60,
        near: 0.7,
        block: 60,
    };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = || args.next().expect("a value after the option");
        match a.as_str() {
            "--whole" => o.whole = value().parse().expect("--whole N"),
            "--near-tokens" => o.near_tokens = value().parse().expect("--near-tokens N"),
            "--near" => o.near = value().parse().expect("--near 0.0..1.0"),
            "--block" => o.block = value().parse().expect("--block N"),
            _ => o.roots.push(a),
        }
    }
    if o.roots.is_empty() {
        o.roots.push("src".into());
    }
    o
}

fn collect(roots: &[String]) -> Vec<Func> {
    let mut funcs = Vec::new();
    for root in roots {
        for entry in walkdir::WalkDir::new(root).sort_by_file_name() {
            let entry = entry.expect("a readable directory");
            let path = entry.path().to_string_lossy().replace('\\', "/");
            let test_file = path.ends_with("/tests.rs")
                || path.ends_with("_tests.rs")
                || path.contains("/tests/");
            if !path.ends_with(".rs") || test_file {
                continue;
            }
            let source = std::fs::read_to_string(entry.path()).expect("a readable file");
            let file = syn::parse_file(&source).unwrap_or_else(|e| panic!("{path}: {e}"));
            Collect {
                file: &path,
                funcs: &mut funcs,
                self_ty: String::new(),
            }
            .visit_file(&file);
        }
    }
    funcs
}

/// Groups of functions with the same token list. Returns the pairs they cover.
fn whole(funcs: &[Func], min: usize) -> HashSet<(usize, usize)> {
    let mut groups: HashMap<u64, Vec<usize>> = HashMap::new();
    for (i, f) in funcs
        .iter()
        .enumerate()
        .filter(|(_, f)| f.tokens.len() >= min)
    {
        groups.entry(hash(&f.tokens)).or_default().push(i);
    }
    let mut groups: Vec<_> = groups.into_values().filter(|g| g.len() > 1).collect();
    groups.sort_by_key(|g| (std::cmp::Reverse(funcs[g[0]].tokens.len() * g.len()), g[0]));
    println!(
        "# WHOLE: same normalized body, at least {min} tokens: {} groups",
        groups.len()
    );
    let mut pairs = HashSet::new();
    for g in &groups {
        let f = &funcs[g[0]];
        println!(
            "## [{}] {} copies, {} tokens",
            kind(&f.tokens),
            g.len(),
            f.tokens.len()
        );
        for &i in g {
            println!("- {}", funcs[i].at());
        }
        for (x, &a) in g.iter().enumerate() {
            for &b in &g[x + 1..] {
                pairs.insert((a, b));
            }
        }
    }
    pairs
}

fn near(funcs: &[Func], min: usize, threshold: f64, skip: &HashSet<(usize, usize)>) {
    const K: usize = 8;
    let grams: Vec<HashSet<u64>> = funcs
        .iter()
        .map(|f| match f.tokens.len() >= min {
            true => f.tokens.windows(K).map(hash).collect(),
            false => HashSet::new(),
        })
        .collect();
    let mut index: HashMap<u64, Vec<usize>> = HashMap::new();
    for (i, set) in grams.iter().enumerate() {
        for &g in set {
            index.entry(g).or_default().push(i);
        }
    }
    let mut shared: HashMap<(usize, usize), usize> = HashMap::new();
    // An 8-gram in very many functions is boilerplate and says nothing
    for ids in index.values().filter(|ids| ids.len() <= 60) {
        for (x, &a) in ids.iter().enumerate() {
            for &b in &ids[x + 1..] {
                *shared.entry((a, b)).or_default() += 1;
            }
        }
    }
    let mut found: Vec<_> = shared
        .into_iter()
        .filter(|(pair, _)| !skip.contains(pair))
        .map(|((a, b), n)| {
            (
                n as f64 / (grams[a].len() + grams[b].len() - n) as f64,
                a,
                b,
            )
        })
        .filter(|(j, _, _)| *j >= threshold)
        .collect();
    found.sort_by(|x, y| y.0.total_cmp(&x.0).then((x.1, x.2).cmp(&(y.1, y.2))));
    println!();
    println!(
        "# NEAR: token {K}-gram Jaccard at least {threshold}, at least {min} tokens: {} pairs",
        found.len()
    );
    for (j, a, b) in found {
        let (x, y) = (&funcs[a], &funcs[b]);
        println!("- [{}] {j:.2} {} <> {}", kind(&x.tokens), x.at(), y.at());
    }
}

/// Runs of at least `min` tokens found in two functions, or twice in one.
/// Only the longest run of each pair of functions is printed.
fn blocks(funcs: &[Func], min: usize, skip: &HashSet<(usize, usize)>) {
    let mut index: HashMap<u64, Vec<(usize, usize)>> = HashMap::new();
    for (i, f) in funcs.iter().enumerate() {
        for (at, window) in f.tokens.windows(min).enumerate() {
            index.entry(hash(window)).or_default().push((i, at));
        }
    }
    let mut hits: HashMap<(usize, usize), Vec<(usize, usize)>> = HashMap::new();
    for occ in index.values().filter(|o| (2..=12).contains(&o.len())) {
        for (x, &a) in occ.iter().enumerate() {
            for &b in &occ[x + 1..] {
                let (a, b) = if a <= b { (a, b) } else { (b, a) };
                // Inside one function, the two copies must not overlap
                if a.0 == b.0 && b.1 < a.1 + min {
                    continue;
                }
                hits.entry((a.0, b.0)).or_default().push((a.1, b.1));
            }
        }
    }
    let mut found = Vec::new();
    for ((a, b), mut at) in hits {
        if skip.contains(&(a, b)) {
            continue;
        }
        at.sort_unstable();
        // Consecutive windows on the same diagonal make one run
        let mut runs: Vec<(usize, usize, usize)> = Vec::new();
        for (x, y) in at {
            match runs.last_mut() {
                Some(r) if x == r.0 + r.2 && y == r.1 + r.2 => r.2 += 1,
                _ => runs.push((x, y, 1)),
            }
        }
        let (x, y, n) = runs
            .into_iter()
            .max_by_key(|r| (r.2, std::cmp::Reverse((r.0, r.1))))
            .unwrap();
        let len = n + min - 1;
        let (fa, fb) = (&funcs[a], &funcs[b]);
        found.push((
            len,
            kind(&fa.tokens[x..x + len]),
            fa.block_at(x, len),
            fb.block_at(y, len),
        ));
    }
    found.sort_by(|p, q| {
        q.0.cmp(&p.0)
            .then_with(|| p.2.cmp(&q.2))
            .then_with(|| p.3.cmp(&q.3))
    });
    println!();
    println!(
        "# BLOCK: a run of at least {min} tokens in two functions or twice in one: {} pairs",
        found.len()
    );
    for (len, kind, a, b) in found {
        println!("- [{kind}] {len} tokens: {a} <> {b}");
    }
}

fn main() {
    let o = options();
    let funcs = collect(&o.roots);
    eprintln!("{} functions", funcs.len());
    let same = whole(&funcs, o.whole);
    near(&funcs, o.near_tokens, o.near, &same);
    blocks(&funcs, o.block, &same);
}
