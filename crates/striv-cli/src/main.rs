use std::{env, fs, mem, time::Instant};
use striv_jit::JitCompiler;
use striv_syntax::format_source;

fn ensure_project_bridge(entry_file: &std::path::Path) {
    let abs = std::fs::canonicalize(entry_file).unwrap_or_else(|_| entry_file.to_path_buf());
    let mut cur = abs.parent();
    while let Some(dir) = cur {
        let toml = dir.join("striv.toml");
        if toml.exists() {
            match lang_bindgen::sync_project_dynamic(&toml) {
                Ok((dll_path, _)) => {
                    if let Err(e) = striv_jit::load_project_bridge(&dll_path) {
                        eprintln!("[Striv] Warning: {}", e);
                    }
                }
                Err(e) => {
                    eprintln!("[Striv Bindgen] Error syncing {}: {}", toml.display(), e);
                }
            }
            break;
        }
        cur = dir.parent();
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("help");

    match cmd {
        "run" => {
            let path = args
                .get(2)
                .expect("Please provide a file: cargo run -p striv-cli -- run test.strv");

            ensure_project_bridge(std::path::Path::new(path));
            let start = Instant::now();
            let prog = striv_syntax::load_program_with_imports(std::path::Path::new(path))
                .expect("Failed to load program");
            let mut jit = JitCompiler::new();
            let ptr = jit.compile_program(&prog);
            let elapsed = start.elapsed();

            let main_fn: fn() -> i64 = unsafe { mem::transmute(ptr) };
            let exec_start = Instant::now();
            let res = main_fn();
            let exec_elapsed = exec_start.elapsed();
            println!(
                "Compiled in {:?} | Executed in {:?} -> Result: {}",
                elapsed, exec_elapsed, res
            );
        }
        "new" => {
            let proj_name = args
                .get(2)
                .expect("Projektname angeben: striv new space_game [--odin|--rust]");
            let is_odin = if args.iter().any(|a| a == "--odin") {
                true
            } else if args.iter().any(|a| a == "--rust") {
                false
            } else {
                println!("Welchen Syntax-Stil soll '{}' verwenden?", proj_name);
                println!("  [1] Rust-Style  (fn main(), struct Ship, let x = 10)");
                println!("  [2] Odin-Style  (main :: proc(), Ship :: struct, x := 10)");
                print!("Auswahl [1/2]: ");
                let _ = std::io::Write::flush(&mut std::io::stdout());
                let mut input = String::new();
                let _ = std::io::stdin().read_line(&mut input);
                input.trim() == "2" || input.trim().eq_ignore_ascii_case("odin")
            };
            let is_allman = if args.iter().any(|a| a == "--allman") {
                true
            } else if args.iter().any(|a| a == "--kr") {
                false
            } else {
                println!("Welchen Klammer-Stil (Formatter) soll '{}' verwenden?", proj_name);
                println!("  [1] K&R-Style     (fn main() {{)");
                println!("  [2] Allman-Style  (fn main()\\n{{)");
                print!("Auswahl [1/2]: ");
                let _ = std::io::Write::flush(&mut std::io::stdout());
                let mut b_in = String::new();
                let _ = std::io::stdin().read_line(&mut b_in);
                b_in.trim() == "2" || b_in.trim().eq_ignore_ascii_case("allman")
            };
            let root = std::path::Path::new(proj_name);
            std::fs::create_dir_all(root.join("src")).expect("Konnte src/ nicht anlegen");
            std::fs::create_dir_all(root.join("mods")).expect("Konnte mods/ nicht anlegen");
            std::fs::create_dir_all(root.join(".vscode")).expect("Konnte .vscode/ nicht anlegen");
            let syntax_line = if is_odin { "syntax = \"odin\"\n" } else { "syntax = \"rust\"\n" };
            let braces_line = if is_allman { "braces = \"allman\"\n" } else { "braces = \"kr\"\n" };
            std::fs::write(
                root.join("striv.toml"),
                format!("[package]\nname = \"{}\"\nversion = \"0.1.0\"\n{}{}\n[dependencies]\n", proj_name, syntax_line, braces_line),
            )
            .expect("Konnte striv.toml nicht schreiben");
            let main_src = if is_odin {
                "main :: proc() {\n    msg := \"Hallo aus Striv im Odin-Modus!\"\n    print(msg)\n}\n\ntest_example :: proc() {\n    assert(1 + 1 == 2)\n}\n"
            } else {
                "fn main() {\n    print(\"Willkommen in Striv!\")\n}\n\nfn test_example() {\n    assert(1 + 1 == 2)\n}\n"
            };
            std::fs::write(root.join("src/main.strv"), main_src)
                .expect("Konnte src/main.strv nicht schreiben");
            std::fs::write(root.join(".gitignore"), "target/\n.striv-release/\n")
                .expect("Konnte .gitignore nicht schreiben");
            std::fs::write(
                root.join(".vscode/settings.json"),
                "{\n    \"files.associations\": {\n        \"*.strv\": \"striv\"\n    }\n}\n",
            )
            .expect("Konnte .vscode/settings.json nicht schreiben");
            println!("[Striv] Neues Projekt '{}' ({}) erstellt!", proj_name, if is_odin { "Odin-Style" } else { "Rust-Style" });
        }
        "switch-syntax" => {
            let target = args
                .get(2)
                .expect("Dialekt angeben: striv switch-syntax <odin|rust> [datei.strv]");
            let target_dialect = if target.eq_ignore_ascii_case("odin") {
                striv_syntax::Dialect::Odin
            } else {
                striv_syntax::Dialect::Rust
            };
            let file_path = args.get(3).map(|s| s.as_str()).unwrap_or("src/main.strv");
            let p = std::path::Path::new(file_path);
            let cur_dialect = striv_syntax::detect_dialect_for_path(p);
            let src = std::fs::read_to_string(p).expect("Konnte .strv Datei nicht lesen");
            let prog = striv_syntax::Parser::new_with_dialect(&src, cur_dialect).parse_program();
            let target_braces = if args.iter().any(|a| a == "--allman") {
                striv_syntax::BraceStyle::Allman
            } else if args.iter().any(|a| a == "--kr") {
                striv_syntax::BraceStyle::Kr
            } else {
                striv_syntax::detect_format_options_for_path(p).1
            };
            let converted = striv_syntax::format_program_with_options(&prog, target_dialect, target_braces);
            std::fs::write(p, converted).expect("Konnte .strv Datei nicht schreiben");
            println!("[Striv] '{}' konvertiert zu {:?}!", file_path, target_dialect);
        }
        "bindgen-cs" => {
            let path = args.get(2).expect("Datei angeben: striv bindgen-cs api.strv");
            let out_path = args.get(3).map(|s| s.as_str()).unwrap_or("StrivModApi.cs");
            let src = std::fs::read_to_string(path).expect("Konnte Datei nicht lesen");
            let mut prog = striv_syntax::Parser::new(&src).parse_program();
            striv_syntax::merge_open_enums(&mut prog);
            let cs = striv_syntax::csharp_gen::generate_csharp_bindings(&prog, "striv_game");
            std::fs::write(out_path, cs).expect("Konnte .cs Datei nicht schreiben");
            println!("[Striv] C#-Modding-Bindings erzeugt: {}", out_path);
        }
        "check" => {
            let path = args
                .get(2)
                .expect("Please provide a file: striv check <file.strv>");
            match run_check(std::path::Path::new(path)) {
                Ok(()) => {
                    println!("OK: {}", path);
                }
                Err(count) => {
                    eprintln!("Found {} error(s) in {}", count, path);
                    std::process::exit(1);
                }
            }
        }
        "test" => {
            let path = args
                .get(2)
                .expect("Please provide a file or directory: striv test <file_or_dir>");
            let files = collect_strv_files(std::path::Path::new(path));
            if files.is_empty() {
                eprintln!("No .strv files found in '{}'", path);
                std::process::exit(1);
            }

            let mut total_passed = 0usize;
            let mut total_failed = 0usize;
            let mut total_compile = std::time::Duration::ZERO;
            let mut total_exec = std::time::Duration::ZERO;

            for file in &files {
                ensure_project_bridge(file);
                let compile_start = Instant::now();
                let prog = match striv_syntax::load_program_with_imports(file) {
                    Ok(p) => p,
                    Err(e) => {
                        eprintln!("  FAIL  {} (load error: {})", file.display(), e);
                        total_failed += 1;
                        continue;
                    }
                };
                let mut jit = JitCompiler::new();
                let tests = jit.compile_tests(&prog);
                let compile_dur = compile_start.elapsed();
                total_compile += compile_dur;

                for (name, test_fn) in tests {
                    lang_runtime::reset_assert_failed();
                    let t0 = Instant::now();
                    test_fn();
                    let dur = t0.elapsed();
                    total_exec += dur;
                    let label = if files.len() > 1 {
                        format!("{}::{}", file.display(), name)
                    } else {
                        name
                    };
                    if let Some(msg) = lang_runtime::take_assert_failed() {
                        println!("  FAIL  {} ({:?}): {}", label, dur, msg);
                        total_failed += 1;
                    } else {
                        println!("  PASS  {} ({:?})", label, dur);
                        total_passed += 1;
                    }
                }
            }
            println!("--------------------------------------------------");
            println!(
                "{} passed, {} failed (compiled in {:?}, ran in {:?})",
                total_passed, total_failed, total_compile, total_exec
            );
            if total_failed > 0 {
                std::process::exit(1);
            }
        }
        "fmt" => {
            let path = args
                .get(2)
                .expect("Please provide a file: cargo run -p striv-cli -- fmt test.strv");

            let start = Instant::now();
            let source = fs::read_to_string(path).expect("Could not read file");
            let formatted = format_source(&source);
            fs::write(path, formatted).expect("Could not save file");
            println!("Formatted '{}' in {:?}", path, start.elapsed());
        }
        "dev" => {
            let path = args
                .get(2)
                .expect("Please provide a file: striv dev src/main.strv");

            ensure_project_bridge(std::path::Path::new(path));
            lang_runtime::set_live_reload_enabled(true);
            lang_runtime::start_tweak_server();

            let run_once = |p: &str| {
                let src = match fs::read_to_string(p) {
                    Ok(s) => s,
                    Err(e) => {
                        println!("[Striv] Could not read '{}': {}", p, e);
                        return;
                    }
                };
                let dialect = if fs::read_to_string("striv.toml")
                    .unwrap_or_default()
                    .contains("syntax = \"odin\"")
                {
                    striv_syntax::Dialect::Odin
                } else {
                    striv_syntax::Dialect::Rust
                };
                let start = Instant::now();
                let prog = match striv_syntax::load_program_with_imports(std::path::Path::new(p)) {
                    Ok(pr) => pr,
                    Err(e) => {
                        println!("[Striv] Error: {}", e);
                        return;
                    }
                };
                let extra_tweaks: Vec<String> = prog.tweaks.iter().map(|(n, _)| n.clone()).collect();
                let errs = striv_syntax::check_diagnostics_with_dialect_and_tweaks(
                    &src,
                    dialect,
                    &extra_tweaks,
                );
                if !errs.is_empty() {
                    println!("[Striv] Waiting for fix: {}", errs[0].message);
                    return;
                }
                let mut jit = JitCompiler::new();
                let ptr = jit.compile_program(&prog);
                jit.publish_live_slots();
                println!("[Striv] Compiled in {:?} -> running...", start.elapsed());
                let main_fn: fn() -> i64 = unsafe { mem::transmute(ptr) };
                let _ = main_fn();
            };

            let watch_path = path.clone();
            std::thread::spawn(move || {
                let latest_strv_mod = |entry: &str| -> Option<std::time::SystemTime> {
                    let p = std::path::Path::new(entry);
                    let dir = p.parent().unwrap_or_else(|| std::path::Path::new("."));
                    let mut latest = fs::metadata(p).and_then(|m| m.modified()).ok();
                    if let Ok(rd) = fs::read_dir(dir) {
                        for ent in rd.flatten() {
                            let ep = ent.path();
                            if ep.extension().and_then(|e| e.to_str()) == Some("strv") {
                                if let Ok(m) = ep.metadata().and_then(|m| m.modified()) {
                                    if latest.map(|l| m > l).unwrap_or(true) {
                                        latest = Some(m);
                                    }
                                }
                            }
                        }
                    }
                    latest
                };
                let mut last_mod = latest_strv_mod(&watch_path);
                loop {
                    std::thread::sleep(std::time::Duration::from_millis(150));
                    let now_mod = latest_strv_mod(&watch_path);
                    if now_mod != last_mod {
                        last_mod = now_mod;
                        std::thread::sleep(std::time::Duration::from_millis(30));
                        let t0 = Instant::now();
                        let p = std::path::Path::new(&watch_path);
                        let prog = match striv_syntax::load_program_with_imports(p) {
                            Ok(pr) => pr,
                            Err(e) => {
                                println!("[Striv] Load error: {}", e);
                                continue;
                            }
                        };
                        let src = match fs::read_to_string(p) {
                            Ok(s) => s,
                            Err(e) => {
                                println!("[Striv] Could not read '{}': {}", watch_path, e);
                                continue;
                            }
                        };
                        let dialect = striv_syntax::detect_dialect_for_path(p);
                        let extra_tweaks: Vec<String> =
                            prog.tweaks.iter().map(|(n, _)| n.clone()).collect();
                        let errs = striv_syntax::check_diagnostics_with_dialect_and_tweaks(
                            &src,
                            dialect,
                            &extra_tweaks,
                        );
                        if !errs.is_empty() {
                            println!("[Striv] Waiting for fix: {}", errs[0].message);
                            continue;
                        }
                        let mut jit = Box::new(JitCompiler::new());
                        if let Err(e) = jit.try_compile_program(&prog) {
                            println!("[Striv] Compile error: {}", e);
                            continue;
                        }
                        let n = jit.publish_live_slots();
                        Box::leak(jit);
                        println!(
                            "[Striv Hot-Reload] Live-updated {} functions in {:?}",
                            n,
                            t0.elapsed()
                        );
                    }
                }
            });

            println!(
                "[Striv] Dev-Watcher running! Edit '{}' and press Ctrl+S to hot-reload (Ctrl+C to stop).",
                path
            );
            loop {
                lang_runtime::take_dev_reload();
                run_once(path);
                while !lang_runtime::take_dev_reload() {
                    std::thread::sleep(std::time::Duration::from_millis(80));
                }
            }
        }
        "live" => {
            let path = args
                .get(2)
                .expect("Please provide a file: striv-cli live test.strv");

            lang_runtime::start_tweak_server();
            let prog = striv_syntax::load_program_with_imports(std::path::Path::new(path))
                .expect("Failed to load program");
            let mut jit = JitCompiler::new();
            let ptr = jit.compile_program(&prog);
            let main_fn: fn() -> i64 = unsafe { mem::transmute(ptr) };

            println!("Starting live loop (Ctrl+C to stop)...");
            loop {
                main_fn();
                std::thread::sleep(std::time::Duration::from_millis(800));
            }
        }
        "build" => {
            let path = args
                .get(2)
                .expect("Please provide a file: striv-cli build main.strv");
            let entry = std::path::Path::new(path);
            let app_name = entry
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("striv_app");

            let start = Instant::now();
            let prog =
                striv_syntax::load_program_with_imports(entry).expect("Failed to load modules");
            let comptime_consts = striv_jit::eval_comptime_consts(&prog);
            let rust_code =
                striv_syntax::release_gen::transpile_to_rust_with_consts(&prog, &comptime_consts);

            let _ = fs::create_dir_all(".striv-release/src");
            let deps_section =
                fs::read_to_string("striv.toml").unwrap_or_else(|_| "[dependencies]\n".into());
            let cargo_toml = format!(
                "[workspace]\n\n[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n{}\n",
                app_name, deps_section
            );

            fs::write(".striv-release/Cargo.toml", cargo_toml).unwrap();
            fs::write(".striv-release/src/main.rs", rust_code).unwrap();

            println!("[Striv] Compiling optimized release EXE with LLVM...");
            let status = std::process::Command::new("cargo")
                .args([
                    "build",
                    "--release",
                    "--manifest-path",
                    ".striv-release/Cargo.toml",
                ])
                .status()
                .expect("Failed to launch cargo");

            if status.success() {
                let built_exe = format!(".striv-release/target/release/{}.exe", app_name);
                let out_exe = format!("{}.exe", app_name);
                fs::copy(&built_exe, &out_exe).expect("Failed to copy built executable");
                println!(
                    "[Striv] Done in {:?}! Standalone executable created: {}",
                    start.elapsed(),
                    out_exe
                );
            }
        }
        "add" => {
            let spec = args.get(2).expect(
                "Paket angeben: striv add <crate[@version] | git:user/repo> [-F feat1,feat2]",
            );
            let toml_path = std::path::Path::new("striv.toml");

            let mut features: Vec<String> = Vec::new();
            let mut i = 3;
            while i < args.len() {
                if (args[i] == "-F" || args[i] == "--features") && i + 1 < args.len() {
                    features.extend(
                        args[i + 1]
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty()),
                    );
                    i += 2;
                } else {
                    i += 1;
                }
            }

            if spec.starts_with("git:")
                || spec.starts_with("https://")
                || spec.starts_with("http://")
            {
                let url = if let Some(short) = spec.strip_prefix("git:") {
                    format!("https://github.com/{}.git", short.trim_start_matches('/'))
                } else {
                    spec.clone()
                };
                let pkg_name = url
                    .trim_end_matches(".git")
                    .rsplit('/')
                    .next()
                    .expect("Ungültige Git-URL")
                    .to_string();

                let dest = std::path::Path::new(".striv").join("pkgs").join(&pkg_name);
                if dest.exists() {
                    let _ = fs::remove_dir_all(&dest);
                }
                fs::create_dir_all(dest.parent().unwrap()).unwrap();
                let status = std::process::Command::new("git")
                    .args(["clone", "--depth", "1", &url, dest.to_str().unwrap()])
                    .status()
                    .expect("Konnte `git clone` nicht starten");
                assert!(status.success(), "Git-Clone fehlgeschlagen für {}", url);

                upsert_toml_entry(
                    toml_path,
                    "striv-packages",
                    &pkg_name,
                    &format!("\"{}\"", url),
                );
                println!(
                    "[Striv] Striv-Paket '{}' installiert (.striv/pkgs/{})",
                    pkg_name, pkg_name
                );
            } else {
                let (crate_name, version) = if let Some((n, v)) = spec.split_once('@') {
                    (n.to_string(), v.to_string())
                } else {
                    let v = lookup_latest_crate_version(spec).unwrap_or_else(|e| panic!("{}", e));
                    (spec.to_string(), v)
                };

                let rhs = if features.is_empty() {
                    format!("\"{}\"", version)
                } else {
                    let feats: Vec<String> = features.iter().map(|f| format!("\"{}\"", f)).collect();
                    format!(
                        "{{ version = \"{}\", features = [{}] }}",
                        version,
                        feats.join(", ")
                    )
                };

                upsert_toml_entry(toml_path, "dependencies", &crate_name, &rhs);
                println!("[Striv] + {} v{} -> striv.toml", crate_name, version);

                if !args.iter().any(|a| a == "--no-sync") {
                    let (code, summary) = lang_bindgen::sync_project("striv.toml");
                    fs::write("crates/lang-runtime/src/generated_bridge.rs", code)
                        .expect("Could not write generated_bridge.rs");
                    println!(
                        "[Striv] Synced {} crate(s): {} struct vault(s), {} enum(s), {} function(s)",
                        summary.crate_count,
                        summary.struct_count,
                        summary.enum_count,
                        summary.fn_count
                    );
                }
            }
        }
        "remove" => {
            let name = args.get(2).expect("Paketname angeben: striv remove <name>");
            let toml_path = std::path::Path::new("striv.toml");
            let pkg_dir = std::path::Path::new(".striv").join("pkgs").join(name);
            if pkg_dir.exists() {
                let _ = fs::remove_dir_all(&pkg_dir);
            }
            if remove_toml_entry(toml_path, name) {
                println!("[Striv] - '{}' aus striv.toml entfernt", name);
            } else {
                println!("[Striv] Paket '{}' war nicht in striv.toml eingetragen", name);
            }
        }
        "sync" => {
            let toml_path = args.get(2).map(|s| s.as_str()).unwrap_or("striv.toml");
            let p = std::path::Path::new(toml_path);
            match lang_bindgen::sync_project_dynamic(p) {
                Ok((dll_path, summary)) => {
                    println!(
                        "[Striv] Synced {} crate(s), {} function(s) -> {}",
                        summary.crate_count,
                        summary.fn_count,
                        dll_path.display()
                    );
                }
                Err(e) => {
                    eprintln!("[Striv] Dynamic sync skipped ({}), falling back to runtime bridge", e);
                    let (code, summary) = lang_bindgen::sync_project(toml_path);
                    fs::write("crates/lang-runtime/src/generated_bridge.rs", code)
                        .expect("Could not write generated_bridge.rs");
                    println!(
                        "[Striv] Synced {} crate(s): {} struct vault(s), {} enum(s), {} function(s) -> crates/lang-runtime/src/generated_bridge.rs",
                        summary.crate_count, summary.struct_count, summary.enum_count, summary.fn_count
                    );
                }
            }
        }
        "bindgen" => {
            let input = args
                .get(2)
                .expect("Please provide a Rust file: striv-cli bindgen bridge.rs");
            let rust_src = fs::read_to_string(input).expect("Could not read file");
            let (code, funcs) = lang_bindgen::generate_rust_bridge(&rust_src);

            fs::write("crates/lang-runtime/src/generated_bridge.rs", code)
                .expect("Could not write generated_bridge.rs");

            println!("[Striv] Exported {} Rust functions for Striv:", funcs.len());
            for f in funcs {
                println!(
                    "  -> {} ({} params) => {}",
                    f.striv_name, f.param_count, f.c_symbol
                );
            }
        }
        "lsp" => {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(lang_lsp::run_lsp_server());
        }
        _ => {
            println!(
                "Commands:\n  run <file.strv> - Compile & run immediately\n  add <crate|git:user/repo> - Add Rust crate or Striv package\n  remove <name> - Remove package\n  fmt <file.strv> - Format code automatically"
            );
        }
    }
}

fn lookup_latest_crate_version(crate_name: &str) -> Result<String, String> {
    let out = std::process::Command::new("cargo")
        .args(["search", crate_name, "--limit", "5"])
        .output()
        .map_err(|e| format!("Konnte `cargo search` nicht ausführen: {}", e))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    for line in stdout.lines() {
        if let Some((left, _)) = line.split_once('#') {
            if let Some((name_part, ver_part)) = left.split_once('=') {
                if name_part.trim() == crate_name {
                    let ver = ver_part.trim().trim_matches('"').to_string();
                    return Ok(ver);
                }
            }
        }
    }
    Err(format!(
        "Crate '{}' wurde auf crates.io nicht gefunden",
        crate_name
    ))
}

fn upsert_toml_entry(toml_path: &std::path::Path, section: &str, key: &str, value_rhs: &str) {
    let content =
        fs::read_to_string(toml_path).unwrap_or_else(|_| "[package]\nname = \"app\"\n".to_string());
    let header = format!("[{}]", section);
    let new_line = format!("{} = {}", key, value_rhs);

    let mut lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();
    let mut sec_start = None;
    let mut sec_end = lines.len();

    for (i, line) in lines.iter().enumerate() {
        let t = line.trim();
        if t == header {
            sec_start = Some(i);
        } else if sec_start.is_some() && t.starts_with('[') && t.ends_with(']') {
            sec_end = i;
            break;
        }
    }

    if let Some(start) = sec_start {
        for i in (start + 1)..sec_end {
            let t = lines[i].trim();
            if let Some((k, _)) = t.split_once('=') {
                if k.trim() == key {
                    lines[i] = new_line;
                    fs::write(toml_path, lines.join("\n") + "\n").unwrap();
                    return;
                }
            }
        }
        lines.insert(sec_end, new_line);
    } else {
        if !lines.last().is_none_or(|l| l.is_empty()) {
            lines.push(String::new());
        }
        lines.push(header);
        lines.push(new_line);
    }
    fs::write(toml_path, lines.join("\n") + "\n").unwrap();
}

fn remove_toml_entry(toml_path: &std::path::Path, key: &str) -> bool {
    let Ok(content) = fs::read_to_string(toml_path) else {
        return false;
    };
    let mut removed = false;
    let kept: Vec<&str> = content
        .lines()
        .filter(|l| {
            if let Some((k, _)) = l.trim().split_once('=') {
                if k.trim() == key {
                    removed = true;
                    return false;
                }
            }
            true
        })
        .collect();
    if removed {
        let _ = fs::write(toml_path, kept.join("\n") + "\n");
    }
    removed
}

fn offset_to_line_col(src: &str, offset: usize) -> (usize, usize) {
    let clamped = offset.min(src.len());
    let mut line = 1usize;
    let mut col = 1usize;
    for b in src.bytes().take(clamped) {
        if b == b'\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}

fn run_check(path: &std::path::Path) -> Result<(), usize> {
    let src = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{}: error: failed to read file: {}", path.display(), e);
            return Err(1);
        }
    };
    let dialect = striv_syntax::detect_dialect_for_path(path);
    let extra_tweaks: Vec<String> = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        || striv_syntax::load_program_with_imports(path),
    )) {
        Ok(Ok(prog)) => prog.tweaks.into_iter().map(|(k, _)| k).collect(),
        Ok(Err(e)) => {
            eprintln!("{}: error: {}", path.display(), e);
            return Err(1);
        }
        Err(_) => Vec::new(),
    };
    let errors =
        striv_syntax::check_diagnostics_with_dialect_and_tweaks(&src, dialect, &extra_tweaks);
    if errors.is_empty() {
        return Ok(());
    }
    for err in &errors {
        let (line, col) = offset_to_line_col(&src, err.span.start);
        eprintln!(
            "{}:{}:{}: error: {}",
            path.display(),
            line,
            col,
            err.message
        );
    }
    Err(errors.len())
}

fn collect_strv_files(path: &std::path::Path) -> Vec<std::path::PathBuf> {
    if path.is_file() {
        return vec![path.to_path_buf()];
    }
    let mut out = Vec::new();
    collect_strv_recursive(path, &mut out);
    out.sort();
    out
}

fn collect_strv_recursive(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if matches!(name, "target" | ".git" | "node_modules") {
                continue;
            }
            collect_strv_recursive(&p, out);
        } else if p.extension().and_then(|s| s.to_str()) == Some("strv") {
            out.push(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_offset_to_line_col() {
        let src = "line1\nline2\nline3";
        assert_eq!(offset_to_line_col(src, 0), (1, 1));
        assert_eq!(offset_to_line_col(src, 6), (2, 1));
        assert_eq!(offset_to_line_col(src, 14), (3, 3));
    }

    #[test]
    fn test_collect_strv_files() {
        let dir = std::env::temp_dir().join("striv_cli_collect_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("sub")).unwrap();
        fs::create_dir_all(dir.join("target")).unwrap();
        fs::write(dir.join("a.strv"), "void fn main() {}\n").unwrap();
        fs::write(dir.join("sub/b.strv"), "void fn main() {}\n").unwrap();
        fs::write(dir.join("sub/ignored.txt"), "hi").unwrap();
        fs::write(dir.join("target/skip.strv"), "void fn main() {}\n").unwrap();

        let files = collect_strv_files(&dir);
        assert_eq!(files.len(), 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_run_check_valid_and_invalid() {
        let dir = std::env::temp_dir().join("striv_cli_check_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let ok_file = dir.join("ok.strv");
        fs::write(&ok_file, "fn main() {\n    let x = 1\n}\n").unwrap();
        assert!(run_check(&ok_file).is_ok());

        let bad_file = dir.join("bad.strv");
        fs::write(&bad_file, "fn main() {\n    let x = 0xZZZZ\n}\n").unwrap();
        assert!(run_check(&bad_file).is_err());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_upsert_and_remove_toml_entry() {
        let tmp = std::env::temp_dir().join("striv_test_toml_pkg.toml");
        let _ = fs::remove_file(&tmp);

        upsert_toml_entry(&tmp, "dependencies", "glam", "\"0.29\"");
        upsert_toml_entry(
            &tmp,
            "dependencies",
            "wgpu",
            "{ version = \"24\", features = [\"wgsl\"] }",
        );
        let content = fs::read_to_string(&tmp).unwrap();
        assert!(content.contains("[dependencies]"));
        assert!(content.contains("glam = \"0.29\""));
        assert!(content.contains("wgpu = { version = \"24\", features = [\"wgsl\"] }"));

        assert!(remove_toml_entry(&tmp, "glam"));
        let after = fs::read_to_string(&tmp).unwrap();
        assert!(!after.contains("glam ="));
        assert!(after.contains("wgpu ="));
        let _ = fs::remove_file(&tmp);
    }
}
