use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use syn::{
    Fields, FnArg, GenericArgument, ImplItem, Item, PathArguments, ReturnType, Type, Visibility,
};

#[derive(Debug, Clone)]
pub struct EnumInfo {
    pub name: String,
    pub pub_path: String,
    pub variants: Vec<String>,
    pub file: String,
    pub line: u32,
}

#[derive(Debug, Clone)]
pub enum ArgKind {
    Int(String),             // i8..i64, u8..u64, isize, usize
    Bool,                    // bool
    Float(String),           // f32, f64
    StrRef,                  // &str
    OwnedStr,                // String
    U32Slice,                // &[u32]
    U8Slice,                 // &[u8]
    IntoStr,                 // impl Into<String> / AsRef<str>
    AsPath,                  // impl AsRef<Path>
    MutFloat(String),        // &mut f32 / &mut f64
    MutInt(String),          // &mut i32 / &mut i64 / &mut bool
    Enum(String),            // unit enum in same crate
    Handle(String),          // struct in same crate (by value)
    HandleRef(String, bool), // (&T, is_mut)
}

#[derive(Debug, Clone)]
pub enum RetKind {
    Unit,
    Int,
    Bool,
    Float,
    Str,
    OptionInt,
    OptionFloat,
    OptionStr,
    OptionHandle(String),
    Handle(String),
    ResultInt,
    ResultFloat,
    ResultBool,
    ResultStr,
    ResultHandle(String),
    ResultUnit,
}

#[derive(Debug, Clone)]
pub struct MethodInfo {
    pub struct_name: Option<String>, // None for free functions
    pub pub_path: String,
    pub name: String,
    pub receiver: Option<bool>, // None = assoc/free, Some(false) = &self, Some(true) = &mut self
    pub is_async: bool,
    pub args: Vec<ArgKind>,
    pub arg_metas: Vec<(String, String)>,
    pub ret: RetKind,
    pub ret_str: String,
    pub doc: String,
    pub file: String,
    pub line: u32,
}

#[derive(Debug, Clone)]
pub struct CrateApi {
    pub crate_name: String,
    pub enums: Vec<EnumInfo>,
    pub structs: Vec<String>,
    pub struct_paths: std::collections::HashMap<String, String>,
    pub methods: Vec<MethodInfo>,
}

pub fn parse_striv_toml_full(content: &str) -> Vec<(String, String)> {
    let mut deps = Vec::new();
    let mut in_deps = false;
    for line in content.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if t.starts_with('[') {
            in_deps = t == "[dependencies]" || t == "[rust-dependencies]";
            continue;
        }
        if in_deps {
            if let Some((k, v)) = t.split_once('=') {
                let name = k.trim().to_string();
                let val = v.trim().to_string();
                if !name.is_empty() && !val.is_empty() {
                    deps.push((name, val));
                }
            }
        }
    }
    deps
}

pub fn resolve_crate_sources_in(project_dir: &Path, deps: &[(String, String)]) -> Vec<(String, PathBuf)> {
    let host_dir = project_dir.join(".striv-host");
    let src_dir = host_dir.join("src");
    fs::create_dir_all(&src_dir).expect("Failed to create .striv-host/src");

    let mut cargo_toml = String::from(
        "[workspace]\n\n[package]\nname = \"striv_host_bridge\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\ncrate-type = [\"cdylib\"]\n\n[dependencies]\n",
    );
    if !deps.iter().any(|(n, _)| n == "slotmap") {
        cargo_toml.push_str("slotmap = \"1\"\n");
    }
    if !deps.iter().any(|(n, _)| n == "pollster") {
        cargo_toml.push_str("pollster = \"1\"\n");
    }
    for (name, val) in deps {
        if val.starts_with('{') {
            cargo_toml.push_str(&format!("{} = {}\n", name, val));
        } else {
            let ver = val.trim_matches('"');
            cargo_toml.push_str(&format!("{} = \"{}\"\n", name, ver));
        }
    }
    fs::write(host_dir.join("Cargo.toml"), cargo_toml)
        .expect("Failed to write .striv-host/Cargo.toml");
    let lib_file = src_dir.join("lib.rs");
    if !lib_file.exists() {
        fs::write(&lib_file, "").expect("Failed to write .striv-host/src/lib.rs");
    }

    let manifest = host_dir.join("Cargo.toml");
    let output = Command::new("cargo")
        .args([
            "metadata",
            "--manifest-path",
            manifest.to_str().unwrap_or(".striv-host/Cargo.toml"),
            "--format-version",
            "1",
        ])
        .output()
        .expect("Failed to execute cargo metadata");

    if !output.status.success() {
        panic!(
            "cargo metadata failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let meta: CargoMetadata =
        serde_json::from_slice(&output.stdout).expect("Failed to parse cargo metadata JSON");

    let mut resolved = Vec::new();
    for (dep_name, _) in deps {
        if let Some(pkg) = meta.packages.iter().find(|p| p.name == *dep_name) {
            if let Some(lib_target) = pkg
                .targets
                .iter()
                .find(|t| t.kind.iter().any(|k| k == "lib" || k == "rlib"))
            {
                resolved.push((
                    dep_name.replace('-', "_"),
                    PathBuf::from(&lib_target.src_path),
                ));
            }
        }
    }
    resolved
}

pub fn parse_striv_toml(content: &str) -> Vec<(String, String)> {
    let mut deps = Vec::new();
    let mut in_deps = false;
    for line in content.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if t.starts_with('[') {
            in_deps = t == "[dependencies]";
            continue;
        }
        if in_deps {
            if let Some((k, v)) = t.split_once('=') {
                let name = k.trim().to_string();
                let ver = v.trim().trim_matches('"').to_string();
                if !name.is_empty() && !ver.is_empty() {
                    deps.push((name, ver));
                }
            }
        }
    }
    deps
}

#[derive(Deserialize)]
struct CargoMetadata {
    packages: Vec<CargoPackage>,
}

#[derive(Deserialize)]
struct CargoPackage {
    name: String,
    targets: Vec<CargoTarget>,
}

#[derive(Deserialize)]
struct CargoTarget {
    kind: Vec<String>,
    src_path: String,
}

pub fn resolve_crate_sources(deps: &[(String, String)]) -> Vec<(String, PathBuf)> {
    let host_dir = Path::new(".striv-host");
    let src_dir = host_dir.join("src");
    fs::create_dir_all(&src_dir).expect("Failed to create .striv-host/src");

    let mut cargo_toml = String::from(
        "[workspace]\n\n[package]\nname = \"striv-host-cache\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n",
    );
    for (name, ver) in deps {
        cargo_toml.push_str(&format!("{} = \"{}\"\n", name, ver));
    }
    fs::write(host_dir.join("Cargo.toml"), cargo_toml)
        .expect("Failed to write .striv-host/Cargo.toml");
    let lib_file = src_dir.join("lib.rs");
    if !lib_file.exists() {
        fs::write(&lib_file, "").expect("Failed to write .striv-host/src/lib.rs");
    }

    let output = Command::new("cargo")
        .args([
            "metadata",
            "--manifest-path",
            ".striv-host/Cargo.toml",
            "--format-version",
            "1",
        ])
        .output()
        .expect("Failed to execute cargo metadata");

    if !output.status.success() {
        panic!(
            "cargo metadata failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    let meta: CargoMetadata =
        serde_json::from_slice(&output.stdout).expect("Failed to parse cargo metadata JSON");

    let mut resolved = Vec::new();
    for (dep_name, _) in deps {
        if let Some(pkg) = meta.packages.iter().find(|p| p.name == *dep_name) {
            if let Some(lib_target) = pkg
                .targets
                .iter()
                .find(|t| t.kind.iter().any(|k| k == "lib" || k == "rlib"))
            {
                resolved.push((
                    dep_name.replace('-', "_"),
                    PathBuf::from(&lib_target.src_path),
                ));
            }
        }
    }
    resolved
}

fn is_disabled_cfg(attrs: &[syn::Attribute]) -> bool {
    for attr in attrs {
        if attr.path().is_ident("cfg") {
            let s = attr
                .meta
                .require_list()
                .map(|l| l.tokens.to_string())
                .unwrap_or_default();
            if s.contains("feature") {
                return true;
            }
            if s.contains("not") && s.contains("windows") {
                return true;
            }
            if s.contains("not (") || s.contains("not(") {
                continue;
            }
            let forbidden = [
                "unix",
                "linux",
                "macos",
                "freebsd",
                "netbsd",
                "openbsd",
                "dragonfly",
                "wasm",
                "android",
                "ios",
                "redox",
                "test",
            ];
            if forbidden.iter().any(|k| s.contains(k)) && !s.contains("windows") {
                return true;
            }
        }
    }
    false
}

fn is_doc_hidden(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        if attr.path().is_ident("doc") {
            attr.meta
                .require_list()
                .map(|l| l.tokens.to_string().contains("hidden"))
                .unwrap_or(false)
        } else {
            false
        }
    })
}

fn has_type_or_const_generics(generics: &syn::Generics) -> bool {
    generics
        .params
        .iter()
        .any(|p| matches!(p, syn::GenericParam::Type(_) | syn::GenericParam::Const(_)))
}

fn collect_use_exports(
    tree: &syn::UseTree,
    prefix: &mut Vec<String>,
    out_named: &mut std::collections::HashMap<String, String>,
    out_globs: &mut Vec<String>,
    mod_path: &str,
) {
    match tree {
        syn::UseTree::Name(n) => {
            let name = n.ident.to_string();
            let full = if mod_path.is_empty() {
                name.clone()
            } else {
                format!("{}::{}", mod_path, name)
            };
            out_named.entry(name).or_insert(full);
        }
        syn::UseTree::Rename(r) => {
            let name = r.rename.to_string();
            let full = if mod_path.is_empty() {
                name.clone()
            } else {
                format!("{}::{}", mod_path, name)
            };
            out_named.entry(name).or_insert(full);
        }
        syn::UseTree::Path(p) => {
            prefix.push(p.ident.to_string());
            collect_use_exports(&p.tree, prefix, out_named, out_globs, mod_path);
            prefix.pop();
        }
        syn::UseTree::Group(g) => {
            for t in &g.items {
                collect_use_exports(t, prefix, out_named, out_globs, mod_path);
            }
        }
        syn::UseTree::Glob(_) => {
            let glob_mod = prefix
                .iter()
                .filter(|s| s.as_str() != "self" && s.as_str() != "crate")
                .cloned()
                .collect::<Vec<_>>()
                .join("::");
            if !glob_mod.is_empty() {
                out_globs.push(glob_mod);
            }
        }
    }
}

struct ScannedItem {
    file_path: PathBuf,
    mod_path: String,
    is_pub_mod: bool,
    item: Item,
}

fn collect_all_items(
    file_path: &Path,
    mod_path: &str,
    is_pub_mod: bool,
    items: &mut Vec<ScannedItem>,
    root_exports: &mut std::collections::HashMap<String, String>,
    root_globs: &mut Vec<String>,
    is_root: bool,
    depth: usize,
) {
    if depth > 4 {
        return;
    }
    let Ok(source) = fs::read_to_string(file_path) else {
        return;
    };
    let Ok(parsed) = syn::parse_file(&source) else {
        return;
    };
    let dir = file_path.parent().unwrap_or(Path::new("."));
    let stem = file_path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let mut sub_mods = Vec::new();
    for item in parsed.items {
        if is_root {
            match &item {
                Item::Use(u)
                    if matches!(u.vis, Visibility::Public(_))
                        && !is_disabled_cfg(&u.attrs)
                        && !is_doc_hidden(&u.attrs) =>
                {
                    let mut prefix = Vec::new();
                    collect_use_exports(&u.tree, &mut prefix, root_exports, root_globs, "");
                }
                Item::Struct(s)
                    if matches!(s.vis, Visibility::Public(_))
                        && !is_disabled_cfg(&s.attrs)
                        && !is_doc_hidden(&s.attrs) =>
                {
                    let name = s.ident.to_string();
                    root_exports.entry(name.clone()).or_insert(name);
                }
                Item::Enum(e)
                    if matches!(e.vis, Visibility::Public(_))
                        && !is_disabled_cfg(&e.attrs)
                        && !is_doc_hidden(&e.attrs) =>
                {
                    let name = e.ident.to_string();
                    root_exports.entry(name.clone()).or_insert(name);
                }
                _ => {}
            }
        }
        if let Item::Mod(ref m) = item {
            if is_disabled_cfg(&m.attrs) || is_doc_hidden(&m.attrs) {
                continue;
            }
            let child_pub = is_pub_mod && matches!(m.vis, Visibility::Public(_));
            let mod_name = m.ident.to_string();
            let child_mod_path = if mod_path.is_empty() {
                mod_name.clone()
            } else {
                format!("{}::{}", mod_path, mod_name)
            };
            if m.content.is_none() {
                let sub_dir = if stem == "lib" || stem == "mod" {
                    dir.to_path_buf()
                } else {
                    dir.join(stem)
                };
                let cand1 = sub_dir.join(format!("{}.rs", mod_name));
                let cand2 = sub_dir.join(&mod_name).join("mod.rs");
                if cand1.exists() {
                    sub_mods.push((cand1, child_mod_path, child_pub));
                } else if cand2.exists() {
                    sub_mods.push((cand2, child_mod_path, child_pub));
                }
            } else if let Some((_, ref inner)) = m.content {
                for sub in inner {
                    items.push(ScannedItem {
                        file_path: file_path.to_path_buf(),
                        mod_path: child_mod_path.clone(),
                        is_pub_mod: child_pub,
                        item: sub.clone(),
                    });
                }
            }
        }
        items.push(ScannedItem {
            file_path: file_path.to_path_buf(),
            mod_path: mod_path.to_string(),
            is_pub_mod,
            item,
        });
    }
    for (sub_path, child_mod_path, child_pub) in sub_mods {
        collect_all_items(
            &sub_path,
            &child_mod_path,
            child_pub,
            items,
            root_exports,
            root_globs,
            false,
            depth + 1,
        );
    }
}

fn resolve_pub_path(
    name: &str,
    mod_path: &str,
    is_pub_mod: bool,
    root_exports: &std::collections::HashMap<String, String>,
    root_globs: &[String],
) -> Option<String> {
    if let Some(p) = root_exports.get(name) {
        return Some(p.clone());
    }
    if !mod_path.is_empty() && root_globs.iter().any(|g| g == mod_path) {
        return Some(name.to_string());
    }
    if is_pub_mod {
        if mod_path.is_empty() {
            return Some(name.to_string());
        }
        return Some(format!("{}::{}", mod_path, name));
    }
    None
}

pub fn scan_crate_api(crate_name: &str, lib_rs: &Path) -> CrateApi {
    let mut all_items = Vec::new();
    let mut root_exports = std::collections::HashMap::new();
    let mut root_globs = Vec::new();
    collect_all_items(
        lib_rs,
        "",
        true,
        &mut all_items,
        &mut root_exports,
        &mut root_globs,
        true,
        0,
    );

    let mut enums = Vec::new();
    let mut structs = Vec::new();
    let mut struct_paths = std::collections::HashMap::<String, String>::new();
    let mut struct_files = std::collections::HashMap::<String, PathBuf>::new();
    let mut default_structs = Vec::new();

    // Pass 1: collect public unit-only enums and public structs reachable via a valid public path
    for si in &all_items {
        match &si.item {
            Item::Enum(e)
                if matches!(e.vis, Visibility::Public(_))
                    && !is_disabled_cfg(&e.attrs)
                    && !is_doc_hidden(&e.attrs) =>
            {
                let name = e.ident.to_string();
                let Some(pub_path) =
                    resolve_pub_path(&name, &si.mod_path, si.is_pub_mod, &root_exports, &root_globs)
                else {
                    continue;
                };
                let all_unit = e.variants.iter().all(|v| matches!(v.fields, Fields::Unit));
                if all_unit
                    && !e.variants.is_empty()
                    && !enums.iter().any(|x: &EnumInfo| x.name == name)
                {
                    let line = find_line_in_file(&si.file_path, &format!("enum {}", name));
                    enums.push(EnumInfo {
                        name,
                        pub_path,
                        variants: e.variants.iter().map(|v| v.ident.to_string()).collect(),
                        file: si.file_path.to_string_lossy().to_string(),
                        line,
                    });
                }
            }
            Item::Struct(s)
                if matches!(s.vis, Visibility::Public(_))
                    && !is_disabled_cfg(&s.attrs)
                    && !is_doc_hidden(&s.attrs)
                    && s.generics.params.is_empty() =>
            {
                let s_name = s.ident.to_string();
                let Some(pub_path) = resolve_pub_path(
                    &s_name,
                    &si.mod_path,
                    si.is_pub_mod,
                    &root_exports,
                    &root_globs,
                ) else {
                    continue;
                };
                if !structs.contains(&s_name) {
                    structs.push(s_name.clone());
                    struct_paths.insert(s_name.clone(), pub_path);
                    struct_files.insert(s_name.clone(), si.file_path.clone());
                    let has_default = s.attrs.iter().any(|a| {
                        a.path().is_ident("derive")
                            && a.meta
                                .require_list()
                                .map(|l| l.tokens.to_string().contains("Default"))
                                .unwrap_or(false)
                    });
                    if has_default {
                        default_structs.push(s_name);
                    }
                }
            }
            _ => {}
        }
    }

    let enum_names: Vec<String> = enums.iter().map(|e| e.name.clone()).collect();
    let mut methods = Vec::new();

    for s_name in &default_structs {
        let s_file = struct_files
            .get(s_name)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let pub_path = struct_paths
            .get(s_name)
            .cloned()
            .unwrap_or_else(|| s_name.clone());
        methods.push(MethodInfo {
            struct_name: Some(s_name.clone()),
            pub_path,
            name: "default".to_string(),
            receiver: None,
            is_async: false,
            args: Vec::new(),
            arg_metas: Vec::new(),
            ret: RetKind::Handle(s_name.clone()),
            ret_str: s_name.clone(),
            doc: format!("Returns the default `{}`.", s_name),
            file: s_file,
            line: 0,
        });
    }

    // Pass 2: collect public methods on structs and public free functions
    for si in &all_items {
        match &si.item {
            Item::Impl(imp)
                if imp.generics.params.is_empty()
                    && !is_disabled_cfg(&imp.attrs)
                    && !is_doc_hidden(&imp.attrs) =>
            {
                let Some(struct_name) = type_ident(&imp.self_ty) else {
                    continue;
                };
                if !structs.contains(&struct_name) {
                    continue;
                }
                if struct_files.get(&struct_name) != Some(&si.file_path) {
                    continue;
                }
                let s_pub_path = struct_paths
                    .get(&struct_name)
                    .cloned()
                    .unwrap_or_else(|| struct_name.clone());
                if let Some((_, trait_path, _)) = &imp.trait_ {
                    if trait_path
                        .segments
                        .last()
                        .map(|s| s.ident == "Default")
                        .unwrap_or(false)
                        && !methods.iter().any(|m| {
                            m.struct_name.as_deref() == Some(&struct_name) && m.name == "default"
                        })
                    {
                        methods.push(MethodInfo {
                            struct_name: Some(struct_name.clone()),
                            pub_path: s_pub_path,
                            name: "default".to_string(),
                            receiver: None,
                            is_async: false,
                            args: Vec::new(),
                            arg_metas: Vec::new(),
                            ret: RetKind::Handle(struct_name.clone()),
                            ret_str: struct_name.clone(),
                            doc: format!("Returns the default `{}`.", struct_name),
                            file: si.file_path.to_string_lossy().to_string(),
                            line: find_line_in_file(&si.file_path, "fn default("),
                        });
                    }
                    continue;
                }
                for impl_item in &imp.items {
                    if let ImplItem::Fn(m) = impl_item {
                        if !matches!(m.vis, Visibility::Public(_))
                            || m.sig.unsafety.is_some()
                            || has_type_or_const_generics(&m.sig.generics)
                            || is_disabled_cfg(&m.attrs)
                            || is_doc_hidden(&m.attrs)
                        {
                            continue;
                        }
                        if let Some(mut info) =
                            parse_sig(Some(&struct_name), &s_pub_path, &m.sig, &enum_names, &structs)
                        {
                            info.doc = extract_docs(&m.attrs);
                            info.file = si.file_path.to_string_lossy().to_string();
                            info.line =
                                find_line_in_file(&si.file_path, &format!("fn {}(", info.name));
                            if !methods
                                .iter()
                                .any(|x| x.struct_name == info.struct_name && x.name == info.name)
                            {
                                methods.push(info);
                            }
                        }
                    }
                }
            }
            Item::Fn(f)
                if matches!(f.vis, Visibility::Public(_))
                    && f.sig.unsafety.is_some() == false
                    && !has_type_or_const_generics(&f.sig.generics)
                    && !is_disabled_cfg(&f.attrs)
                    && !is_doc_hidden(&f.attrs) =>
            {
                let f_name = f.sig.ident.to_string();
                let Some(f_pub_path) = resolve_pub_path(
                    &f_name,
                    &si.mod_path,
                    si.is_pub_mod,
                    &root_exports,
                    &root_globs,
                ) else {
                    continue;
                };
                if let Some(mut info) =
                    parse_sig(None, &f_pub_path, &f.sig, &enum_names, &structs)
                {
                    info.doc = extract_docs(&f.attrs);
                    info.file = si.file_path.to_string_lossy().to_string();
                    info.line = find_line_in_file(&si.file_path, &format!("fn {}(", info.name));
                    if !methods
                        .iter()
                        .any(|x| x.struct_name == info.struct_name && x.name == info.name)
                    {
                        methods.push(info);
                    }
                }
            }
            _ => {}
        }
    }

    CrateApi {
        crate_name: crate_name.to_string(),
        enums,
        structs,
        struct_paths,
        methods,
    }
}

fn type_ident(ty: &Type) -> Option<String> {
    if let Type::Path(tp) = ty {
        tp.path.segments.last().map(|s| s.ident.to_string())
    } else {
        None
    }
}

fn find_line_in_file(path: &Path, needle: &str) -> u32 {
    let Ok(src) = fs::read_to_string(path) else {
        return 0;
    };
    for (idx, line) in src.lines().enumerate() {
        if line.contains(needle) {
            return idx as u32;
        }
    }
    0
}

fn extract_docs(attrs: &[syn::Attribute]) -> String {
    let mut lines = Vec::new();
    for attr in attrs {
        if attr.path().is_ident("doc") {
            if let syn::Meta::NameValue(nv) = &attr.meta {
                if let syn::Expr::Lit(el) = &nv.value {
                    if let syn::Lit::Str(ls) = &el.lit {
                        lines.push(ls.value().trim().to_string());
                    }
                }
            }
        }
    }
    lines.join("\n")
}

fn striv_type_label(kind: &ArgKind) -> String {
    match kind {
        ArgKind::Int(_) => "int".to_string(),
        ArgKind::Bool => "bool".to_string(),
        ArgKind::Float(_) => "float".to_string(),
        ArgKind::StrRef | ArgKind::OwnedStr => "String".to_string(),
        ArgKind::U32Slice => "Vec".to_string(),
        ArgKind::U8Slice => "Bytes".to_string(),
        ArgKind::IntoStr | ArgKind::AsPath => "String".to_string(),
        ArgKind::MutFloat(_) => "float".to_string(),
        ArgKind::MutInt(_) => "int".to_string(),
        ArgKind::Enum(e) => e.clone(),
        ArgKind::Handle(h) | ArgKind::HandleRef(h, _) => h.clone(),
    }
}

fn striv_ret_label(ret: &RetKind) -> String {
    match ret {
        RetKind::Unit | RetKind::ResultUnit => String::new(),
        RetKind::Int | RetKind::OptionInt | RetKind::ResultInt => "int".to_string(),
        RetKind::Bool | RetKind::ResultBool => "bool".to_string(),
        RetKind::Float | RetKind::OptionFloat | RetKind::ResultFloat => "float".to_string(),
        RetKind::Str | RetKind::OptionStr | RetKind::ResultStr => "String".to_string(),
        RetKind::Handle(s) | RetKind::OptionHandle(s) | RetKind::ResultHandle(s) => s.clone(),
    }
}

fn parse_sig(
    struct_name: Option<&str>,
    pub_path: &str,
    sig: &syn::Signature,
    enums: &[String],
    structs: &[String],
) -> Option<MethodInfo> {
    let mut receiver = None;
    let mut args = Vec::new();
    let mut arg_metas = Vec::new();

    for input in &sig.inputs {
        match input {
            FnArg::Receiver(r) => {
                r.reference.as_ref()?; // Skip consuming `self` for now
                receiver = Some(r.mutability.is_some());
            }
            FnArg::Typed(pt) => {
                let kind = classify_arg(&pt.ty, enums, structs)?;
                let p_name = match &*pt.pat {
                    syn::Pat::Ident(pi) => pi.ident.to_string(),
                    _ => format!("arg{}", args.len()),
                };
                arg_metas.push((p_name, striv_type_label(&kind)));
                args.push(kind);
            }
        }
    }

    let ret = classify_ret(&sig.output, struct_name, structs)?;
    let ret_str = striv_ret_label(&ret);
    Some(MethodInfo {
        struct_name: struct_name.map(|s| s.to_string()),
        pub_path: pub_path.to_string(),
        name: sig.ident.to_string(),
        receiver,
        is_async: sig.asyncness.is_some(),
        args,
        arg_metas,
        ret,
        ret_str,
        doc: String::new(),
        file: String::new(),
        line: 0,
    })
}

fn classify_arg(ty: &Type, enums: &[String], structs: &[String]) -> Option<ArgKind> {
    match ty {
        Type::Path(tp) => {
            let ident = tp.path.segments.last()?.ident.to_string();
            match ident.as_str() {
                "i8" | "i16" | "i32" | "i64" | "isize" | "u8" | "u16" | "u32" | "u64" | "usize" => {
                    Some(ArgKind::Int(ident))
                }
                "bool" => Some(ArgKind::Bool),
                "f32" | "f64" => Some(ArgKind::Float(ident)),
                "String" => Some(ArgKind::OwnedStr),
                other if enums.iter().any(|e| e == other) => Some(ArgKind::Enum(other.to_string())),
                other if structs.iter().any(|s| s == other) => {
                    Some(ArgKind::Handle(other.to_string()))
                }
                _ => None,
            }
        }
        Type::Reference(r) => {
            if let Type::Path(tp) = &*r.elem {
                let ident = tp.path.segments.last()?.ident.to_string();
                if ident == "str" && r.mutability.is_none() {
                    return Some(ArgKind::StrRef);
                }
                if structs.iter().any(|s| s == &ident) {
                    return Some(ArgKind::HandleRef(ident, r.mutability.is_some()));
                }
            }
            if let Type::Slice(sl) = &*r.elem {
                if type_ident(&sl.elem).as_deref() == Some("u32") && r.mutability.is_none() {
                    return Some(ArgKind::U32Slice);
                }
                if type_ident(&sl.elem).as_deref() == Some("u8") && r.mutability.is_none() {
                    return Some(ArgKind::U8Slice);
                }
            }
            if r.mutability.is_some() {
                if let Some(id) = type_ident(&r.elem) {
                    if matches!(id.as_str(), "f32" | "f64") {
                        return Some(ArgKind::MutFloat(id));
                    }
                    if matches!(id.as_str(), "i32" | "i64" | "u32" | "u64" | "isize" | "usize" | "bool") {
                        return Some(ArgKind::MutInt(id));
                    }
                }
            }
            None
        }
        Type::ImplTrait(it) => {
            for b in &it.bounds {
                if let syn::TypeParamBound::Trait(tb) = b {
                    let s = tb
                        .path
                        .segments
                        .iter()
                        .map(|seg| seg.ident.to_string())
                        .collect::<Vec<_>>()
                        .join("::");
                    if s.contains("Path") {
                        return Some(ArgKind::AsPath);
                    } else if s.contains("Into") || s.contains("str") || s.contains("ToString") {
                        return Some(ArgKind::IntoStr);
                    }
                }
            }
            None
        }
        _ => None,
    }
}

fn is_int_name(s: &str) -> bool {
    matches!(
        s,
        "i8" | "i16" | "i32" | "i64" | "isize" | "u8" | "u16" | "u32" | "u64" | "usize"
    )
}

fn classify_ret(
    output: &ReturnType,
    self_struct: Option<&str>,
    structs: &[String],
) -> Option<RetKind> {
    let ret_ty = match output {
        ReturnType::Default => return Some(RetKind::Unit),
        ReturnType::Type(_, ty) => &**ty,
    };
    if let Type::Reference(r) = ret_ty {
        if let Type::Path(tp) = &*r.elem {
            if tp.path.segments.last().map(|s| s.ident == "str").unwrap_or(false)
                && r.mutability.is_none()
            {
                return Some(RetKind::Str);
            }
        }
        return None;
    }
    let Type::Path(tp) = ret_ty else {
        return None;
    };

    let seg = tp.path.segments.last()?;
    let ident = seg.ident.to_string();
    match ident.as_str() {
        s if is_int_name(s) => Some(RetKind::Int),
        "bool" => Some(RetKind::Bool),
        "f32" | "f64" => Some(RetKind::Float),
        "String" => Some(RetKind::Str),
        "Self" => self_struct.map(|s| RetKind::Handle(s.to_string())),
        "Option" => {
            if let PathArguments::AngleBracketed(ab) = &seg.arguments {
                if let Some(GenericArgument::Type(inner_ty)) = ab.args.first() {
                    if let Type::Reference(r) = inner_ty {
                        if type_ident(&r.elem).as_deref() == Some("str") && r.mutability.is_none() {
                            return Some(RetKind::OptionStr);
                        }
                        return None;
                    }
                    if let Some(inner_name) = type_ident(inner_ty) {
                        if is_int_name(&inner_name) {
                            return Some(RetKind::OptionInt);
                        }
                        if matches!(inner_name.as_str(), "f32" | "f64") {
                            return Some(RetKind::OptionFloat);
                        }
                        if inner_name == "String" {
                            return Some(RetKind::OptionStr);
                        }
                        if inner_name == "Self" {
                            return self_struct.map(|s| RetKind::OptionHandle(s.to_string()));
                        }
                        if structs.contains(&inner_name) {
                            return Some(RetKind::OptionHandle(inner_name));
                        }
                    }
                }
            }
            None
        }
        "Result" => {
            if let PathArguments::AngleBracketed(ab) = &seg.arguments {
                if let Some(GenericArgument::Type(ok_ty)) = ab.args.first() {
                    if let Type::Tuple(t) = ok_ty {
                        if t.elems.is_empty() {
                            return Some(RetKind::ResultUnit);
                        }
                    }
                    if let Type::Reference(r) = ok_ty {
                        if type_ident(&r.elem).as_deref() == Some("str") && r.mutability.is_none() {
                            return Some(RetKind::ResultStr);
                        }
                        return None;
                    }
                    if let Some(ok_name) = type_ident(ok_ty) {
                        if is_int_name(&ok_name) {
                            return Some(RetKind::ResultInt);
                        }
                        if matches!(ok_name.as_str(), "f32" | "f64") {
                            return Some(RetKind::ResultFloat);
                        }
                        if ok_name == "bool" {
                            return Some(RetKind::ResultBool);
                        }
                        if ok_name == "String" {
                            return Some(RetKind::ResultStr);
                        }
                        if ok_name == "Self" {
                            return self_struct.map(|s| RetKind::ResultHandle(s.to_string()));
                        }
                        if structs.contains(&ok_name) {
                            return Some(RetKind::ResultHandle(ok_name));
                        }
                    }
                }
            }
            None
        }
        other if structs.iter().any(|s| s == other) => Some(RetKind::Handle(other.to_string())),
        _ => None,
    }
}
