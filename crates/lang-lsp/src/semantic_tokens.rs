use std::collections::HashSet;
use tower_lsp::lsp_types::{
    SemanticToken, SemanticTokenModifier, SemanticTokenType, SemanticTokensLegend,
};

pub const TOK_NAMESPACE: u32 = 0;
pub const TOK_TYPE: u32 = 1;
pub const TOK_STRUCT: u32 = 2;
pub const TOK_ENUM: u32 = 3;
pub const TOK_ENUM_MEMBER: u32 = 4;
pub const TOK_FUNCTION: u32 = 5;
pub const TOK_METHOD: u32 = 6;
pub const TOK_PARAMETER: u32 = 7;
pub const TOK_VARIABLE: u32 = 8;
pub const TOK_PROPERTY: u32 = 9;
pub const TOK_NUMBER: u32 = 10;
pub const TOK_STRING: u32 = 11;
pub const TOK_KEYWORD: u32 = 12;
pub const TOK_OPERATOR: u32 = 13;
pub const TOK_COMMENT: u32 = 14;

pub const MOD_DECLARATION: u32 = 1 << 0;
pub const MOD_READONLY: u32 = 1 << 1;
pub const MOD_MUTABLE: u32 = 1 << 2;
pub const MOD_DEFAULT_LIBRARY: u32 = 1 << 3;

pub fn semantic_tokens_legend() -> SemanticTokensLegend {
    SemanticTokensLegend {
        token_types: vec![
            SemanticTokenType::NAMESPACE,
            SemanticTokenType::TYPE,
            SemanticTokenType::STRUCT,
            SemanticTokenType::ENUM,
            SemanticTokenType::ENUM_MEMBER,
            SemanticTokenType::FUNCTION,
            SemanticTokenType::METHOD,
            SemanticTokenType::PARAMETER,
            SemanticTokenType::VARIABLE,
            SemanticTokenType::PROPERTY,
            SemanticTokenType::NUMBER,
            SemanticTokenType::STRING,
            SemanticTokenType::KEYWORD,
            SemanticTokenType::OPERATOR,
            SemanticTokenType::COMMENT,
        ],
        token_modifiers: vec![
            SemanticTokenModifier::DECLARATION,
            SemanticTokenModifier::READONLY,
            SemanticTokenModifier::new("mutable"),
            SemanticTokenModifier::DEFAULT_LIBRARY,
        ],
    }
}

#[derive(Clone, Copy)]
struct RawToken {
    line: u32,
    start: u32,
    length: u32,
    token_type: u32,
    modifiers: u32,
}

fn is_keyword(word: &str) -> bool {
    matches!(
        word,
        "if" | "else"
            | "while"
            | "for"
            | "in"
            | "match"
            | "return"
            | "break"
            | "continue"
            | "defer"
            | "concurrent"
            | "spawn"
            | "parallel"
            | "query"
            | "select"
            | "timeout"
            | "loop"
            | "use"
            | "import"
            | "fn"
            | "proc"
            | "let"
            | "struct"
            | "enum"
            | "open"
            | "extend"
            | "impl"
            | "tweak"
            | "const"
            | "type"
            | "unit"
            | "extern"
            | "foreign"
            | "rust"
            | "test"
            | "mut"
            | "pub"
            | "shared"
            | "lock"
            | "borrow"
            | "region"
            | "sync"
            | "rpc"
            | "as"
            | "mod"
            | "true"
            | "false"
            | "null"
            | "self"
    )
}

fn is_builtin_type(word: &str) -> bool {
    matches!(
        word,
        "int"
            | "float"
            | "str"
            | "f32"
            | "f64"
            | "i32"
            | "i64"
            | "u32"
            | "u64"
            | "u8"
            | "i8"
            | "bool"
            | "String"
            | "cstr"
            | "Vec"
            | "Bytes"
            | "Deque"
            | "Map"
            | "StrMap"
            | "BTree"
            | "Set"
            | "Heap"
            | "Grid"
            | "BitSet"
            | "Channel"
            | "Atomic"
            | "Ecs"
            | "Mods"
            | "entity"
    )
}

fn is_builtin_fn(word: &str) -> bool {
    matches!(
        word,
        "print"
            | "assert"
            | "to_int"
            | "sin"
            | "cos"
            | "tan"
            | "asin"
            | "acos"
            | "atan"
            | "atan2"
            | "sinh"
            | "cosh"
            | "sqrt"
            | "abs"
            | "rem_euclid"
    )
}

fn is_builtin_enum_member(word: &str) -> bool {
    matches!(word, "Ok" | "Err" | "Some" | "None")
}

struct Symbols {
    structs: HashSet<String>,
    enums: HashSet<String>,
    enum_members: HashSet<String>,
    functions: HashSet<String>,
    consts: HashSet<String>,
    namespaces: HashSet<String>,
}

fn collect_symbols(src: &str) -> Symbols {
    let mut syms = Symbols {
        structs: HashSet::new(),
        enums: HashSet::new(),
        enum_members: HashSet::new(),
        functions: HashSet::new(),
        consts: HashSet::new(),
        namespaces: HashSet::new(),
    };
    let mut in_enum = false;
    let mut enum_depth: i32 = 0;

    for line in src.lines() {
        let t = line.trim();
        if t.starts_with("//") {
            continue;
        }
        if in_enum {
            enum_depth += t.matches('{').count() as i32;
            enum_depth -= t.matches('}').count() as i32;
            if let Some(word) = first_ident(t) {
                if enum_depth >= 1 && !word.starts_with("enum") {
                    syms.enum_members.insert(word.to_string());
                }
            }
            if enum_depth <= 0 {
                in_enum = false;
                enum_depth = 0;
            }
            continue;
        }

        let words: Vec<&str> = t.split_whitespace().collect();
        if words.is_empty() {
            continue;
        }
        let start_idx = if words[0] == "pub" { 1 } else { 0 };
        if start_idx + 1 >= words.len() {
            continue;
        }
        let kw = words[start_idx];
        let name = clean_ident(words[start_idx + 1]);
        if name.is_empty() {
            continue;
        }
        match kw {
            "struct" => {
                syms.structs.insert(name.to_string());
            }
            "enum" => {
                syms.enums.insert(name.to_string());
                if t.contains('{') {
                    in_enum = true;
                    enum_depth = t.matches('{').count() as i32 - t.matches('}').count() as i32;
                    if enum_depth <= 0 {
                        in_enum = false;
                    }
                }
            }
            "fn" | "proc" => {
                syms.functions.insert(name.to_string());
            }
            "const" | "tweak" => {
                syms.consts.insert(name.to_string());
            }
            "use" | "import" | "mod" => {
                syms.namespaces.insert(name.to_string());
            }
            _ => {}
        }
    }
    syms
}

fn clean_ident(s: &str) -> &str {
    let end = s
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(s.len());
    &s[..end]
}

fn first_ident(s: &str) -> Option<&str> {
    let start = s.find(|c: char| c.is_ascii_alphabetic() || c == '_')?;
    let id = clean_ident(&s[start..]);
    if id.is_empty() {
        None
    } else {
        Some(id)
    }
}

pub fn compute_semantic_tokens(src: &str) -> Vec<SemanticToken> {
    let syms = collect_symbols(src);
    let mut raw: Vec<RawToken> = Vec::new();
    let mut params: HashSet<String> = HashSet::new();
    let mut mut_vars: HashSet<String> = HashSet::new();
    let mut readonly_vars: HashSet<String> = HashSet::new();
    let mut query_vars: HashSet<String> = HashSet::new();

    let mut in_block_comment = false;
    let mut in_fn_params = false;
    let mut in_query_header = false;
    let mut pending_decl: Option<&'static str> = None;
    let mut pending_mut = false;
    let mut prev_non_ws = '\0';

    for (line_idx, line) in src.lines().enumerate() {
        let line_u32 = line_idx as u32;
        let bytes = line.as_bytes();
        let len = bytes.len();
        let mut i = 0usize;

        while i < len {
            if in_block_comment {
                let start = i;
                if let Some(rel) = line[i..].find("*/") {
                    i += rel + 2;
                    in_block_comment = false;
                } else {
                    i = len;
                }
                raw.push(RawToken {
                    line: line_u32,
                    start: start as u32,
                    length: (i - start) as u32,
                    token_type: TOK_COMMENT,
                    modifiers: 0,
                });
                continue;
            }

            let b = bytes[i];
            if b.is_ascii_whitespace() {
                i += 1;
                continue;
            }

            // Line comment
            if b == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
                raw.push(RawToken {
                    line: line_u32,
                    start: i as u32,
                    length: (len - i) as u32,
                    token_type: TOK_COMMENT,
                    modifiers: 0,
                });
                break;
            }

            // Block comment start
            if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
                let start = i;
                i += 2;
                if let Some(rel) = line[i..].find("*/") {
                    i += rel + 2;
                } else {
                    i = len;
                    in_block_comment = true;
                }
                raw.push(RawToken {
                    line: line_u32,
                    start: start as u32,
                    length: (i - start) as u32,
                    token_type: TOK_COMMENT,
                    modifiers: 0,
                });
                continue;
            }

            // String literal
            if b == b'"' {
                let start = i;
                i += 1;
                while i < len {
                    if bytes[i] == b'\\' && i + 1 < len {
                        i += 2;
                        continue;
                    }
                    if bytes[i] == b'"' {
                        i += 1;
                        break;
                    }
                    i += 1;
                }
                raw.push(RawToken {
                    line: line_u32,
                    start: start as u32,
                    length: (i - start) as u32,
                    token_type: TOK_STRING,
                    modifiers: 0,
                });
                prev_non_ws = '"';
                continue;
            }

            // Numbers
            if b.is_ascii_digit() {
                let start = i;
                if b == b'0' && i + 1 < len && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
                    i += 2;
                    while i < len && (bytes[i].is_ascii_hexdigit() || bytes[i] == b'_') {
                        i += 1;
                    }
                } else {
                    while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                        i += 1;
                    }
                    if i < len && bytes[i] == b'.' && i + 1 < len && bytes[i + 1].is_ascii_digit() {
                        i += 1;
                        while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                            i += 1;
                        }
                    }
                }
                raw.push(RawToken {
                    line: line_u32,
                    start: start as u32,
                    length: (i - start) as u32,
                    token_type: TOK_NUMBER,
                    modifiers: 0,
                });
                prev_non_ws = '0';
                continue;
            }

            // Identifiers & keywords
            if b.is_ascii_alphabetic() || b == b'_' {
                let start = i;
                while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                let word = &line[start..i];
                let mut j = i;
                while j < len && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                let next_is_paren = j < len && bytes[j] == b'(';
                let next_is_double_colon = j + 1 < len && bytes[j] == b':' && bytes[j + 1] == b':';
                let next_is_colon = j < len && bytes[j] == b':' && !next_is_double_colon;

                let (token_type, modifiers) = if let Some(decl_kind) = pending_decl.take() {
                    match decl_kind {
                        "fn" => {
                            params.clear();
                            mut_vars.clear();
                            readonly_vars.clear();
                            query_vars.clear();
                            in_fn_params = true;
                            (TOK_FUNCTION, MOD_DECLARATION)
                        }
                        "struct" => (TOK_STRUCT, MOD_DECLARATION),
                        "enum" => (TOK_ENUM, MOD_DECLARATION),
                        "type" => (TOK_TYPE, MOD_DECLARATION),
                        "const" => (TOK_VARIABLE, MOD_DECLARATION | MOD_READONLY),
                        "use" => (TOK_NAMESPACE, MOD_DECLARATION),
                        "let" => {
                            if word == "mut" {
                                pending_decl = Some("let");
                                pending_mut = true;
                                (TOK_KEYWORD, 0)
                            } else if pending_mut {
                                pending_mut = false;
                                mut_vars.insert(word.to_string());
                                (TOK_VARIABLE, MOD_DECLARATION | MOD_MUTABLE)
                            } else {
                                readonly_vars.insert(word.to_string());
                                (TOK_VARIABLE, MOD_DECLARATION | MOD_READONLY)
                            }
                        }
                        _ => (TOK_VARIABLE, 0),
                    }
                } else if word == "fn" || word == "proc" {
                    pending_decl = Some("fn");
                    (TOK_KEYWORD, 0)
                } else if word == "struct" {
                    pending_decl = Some("struct");
                    (TOK_KEYWORD, 0)
                } else if word == "enum" {
                    pending_decl = Some("enum");
                    (TOK_KEYWORD, 0)
                } else if word == "type" || word == "unit" {
                    pending_decl = Some("type");
                    (TOK_KEYWORD, 0)
                } else if word == "const" || word == "tweak" {
                    pending_decl = Some("const");
                    (TOK_KEYWORD, 0)
                } else if word == "use" || word == "import" || word == "mod" {
                    pending_decl = Some("use");
                    (TOK_KEYWORD, 0)
                } else if word == "let" {
                    pending_decl = Some("let");
                    pending_mut = false;
                    (TOK_KEYWORD, 0)
                } else if word == "query" {
                    in_query_header = true;
                    query_vars.clear();
                    (TOK_KEYWORD, 0)
                } else if is_keyword(word) {
                    if word == "mut" && in_query_header {
                        pending_mut = true;
                    }
                    (TOK_KEYWORD, 0)
                } else if next_is_double_colon {
                    (TOK_NAMESPACE, 0)
                } else if prev_non_ws == '.' {
                    if next_is_paren {
                        (TOK_METHOD, 0)
                    } else {
                        (TOK_PROPERTY, 0)
                    }
                } else if in_fn_params && next_is_colon {
                    params.insert(word.to_string());
                    (TOK_PARAMETER, MOD_DECLARATION)
                } else if in_query_header && next_is_colon {
                    query_vars.insert(word.to_string());
                    let m = if pending_mut {
                        pending_mut = false;
                        MOD_DECLARATION | MOD_MUTABLE
                    } else {
                        MOD_DECLARATION | MOD_READONLY
                    };
                    (TOK_VARIABLE, m)
                } else if is_builtin_enum_member(word) || syms.enum_members.contains(word) {
                    (TOK_ENUM_MEMBER, 0)
                } else if syms.structs.contains(word) {
                    (TOK_STRUCT, 0)
                } else if syms.enums.contains(word) {
                    (TOK_ENUM, 0)
                } else if is_builtin_type(word) {
                    (TOK_TYPE, MOD_DEFAULT_LIBRARY)
                } else if is_builtin_fn(word) {
                    (TOK_FUNCTION, MOD_DEFAULT_LIBRARY)
                } else if syms.functions.contains(word) || next_is_paren {
                    (TOK_FUNCTION, 0)
                } else if syms.consts.contains(word) {
                    (TOK_VARIABLE, MOD_READONLY)
                } else if params.contains(word) {
                    (TOK_PARAMETER, 0)
                } else if query_vars.contains(word) {
                    (TOK_VARIABLE, 0)
                } else if mut_vars.contains(word) {
                    (TOK_VARIABLE, MOD_MUTABLE)
                } else if readonly_vars.contains(word) {
                    (TOK_VARIABLE, MOD_READONLY)
                } else if syms.namespaces.contains(word) {
                    (TOK_NAMESPACE, 0)
                } else if word.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                    (TOK_TYPE, 0)
                } else {
                    (TOK_VARIABLE, 0)
                };

                raw.push(RawToken {
                    line: line_u32,
                    start: start as u32,
                    length: (i - start) as u32,
                    token_type,
                    modifiers,
                });
                prev_non_ws = 'a';
                continue;
            }

            // Track structural delimiters
            if b == b')' && in_fn_params {
                in_fn_params = false;
            }
            if b == b'{' && in_query_header {
                in_query_header = false;
                pending_mut = false;
            }

            // Operators
            if let Some(op_len) = match_operator(&bytes[i..]) {
                raw.push(RawToken {
                    line: line_u32,
                    start: i as u32,
                    length: op_len as u32,
                    token_type: TOK_OPERATOR,
                    modifiers: 0,
                });
                i += op_len;
                prev_non_ws = '=';
                continue;
            }

            prev_non_ws = b as char;
            i += 1;
        }
    }

    raw.sort_by_key(|t| (t.line, t.start));
    raw.dedup_by_key(|t| (t.line, t.start));

    let mut out = Vec::with_capacity(raw.len());
    let mut prev_line = 0u32;
    let mut prev_start = 0u32;
    for tok in raw {
        let delta_line = tok.line - prev_line;
        let delta_start = if delta_line == 0 {
            tok.start - prev_start
        } else {
            tok.start
        };
        out.push(SemanticToken {
            delta_line,
            delta_start,
            length: tok.length,
            token_type: tok.token_type,
            token_modifiers_bitset: tok.modifiers,
        });
        prev_line = tok.line;
        prev_start = tok.start;
    }
    out
}

fn match_operator(rest: &[u8]) -> Option<usize> {
    if rest.len() >= 2 {
        let pair = &rest[..2];
        if matches!(
            pair,
            b"->" | b"=>"
                | b"=="
                | b"!="
                | b"<="
                | b">="
                | b"&&"
                | b"||"
                | b"+="
                | b"-="
                | b"*="
                | b"/="
                | b"<<"
                | b">>"
        ) {
            return Some(2);
        }
    }
    if matches!(
        rest[0],
        b'+' | b'-' | b'*' | b'/' | b'=' | b'<' | b'>' | b'!' | b'&' | b'|' | b'^' | b'~'
    ) {
        return Some(1);
    }
    None
}
