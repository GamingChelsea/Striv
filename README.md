# Striv v1.6.0

**Striv** ist eine speichersichere, JIT-kompilierte Systems- und Simulationssprache (Cranelift) **ohne Garbage Collector** und **ohne `'a`-Lifetimes**. Sie bietet umschaltbare **Rust- & Odin-Syntax**, ein integriertes **Archetype-ECS (StrivEcs 4.0)**, **Universal Bindgen 2.0** für Cargo-Crates und **Live-Reload** direkt aus der CLI.

- **Dokumentation (Live):** https://gamingchelsea.github.io/Striv/
- **Releases & Downloads (`v1.6.0`):** https://github.com/GamingChelsea/Striv/releases/tag/v1.6.0
- **English README:** [README.en.md](README.en.md)

---

## Was ist neu in v1.6.0

- **Universal Bindgen 2.0 (`striv-bindgen-2.0-v10`)**
  - Verfolgt echte öffentliche Pfade (`pub mod` + `pub use` inkl. Glob-Re-Exports), statt blind `crate::Item` zu generieren.
  - Filtert `#[cfg(feature = ...)]`, `#[doc(hidden)]`, `unsafe fn`, generische Funktionen/Methoden und generische/Lifetime-Structs sauber heraus.
  - Unterstützt `String` / `&str` (`'s'`-ABI), `Option<...>` und `Result<...>` Rückgabewerte sowie `ArgKind::OwnedStr` und `Handle` / `HandleRef` ohne doppelte `RefCell`-Borrows.
- **Universelle Live-Reload-Slots (`striv dev`)**
  - Der alte `winit`-spezifische Hot-Swap-Workaround (`HOT_KEY_CB` … `striv_hot_swap_winit_callbacks`) wurde entfernt.
  - `lang_runtime` stellt eine thread-sichere Slot-Tabelle (`set_live_reload_enabled`, `get_or_create_fn_slot`, `update_fn_slot`) bereit; `striv dev` kompiliert bei Änderungen mit `try_compile_program` und ruft `jit.publish_live_slots()` auf.
- **LSP Semantic Highlighting**
  - Vollständige Unterstützung für `textDocument/semanticTokens/full` (15 Token-Typen, 4 Modifikatoren) in VS Code und Zed.
  - Autocomplete für `query`-Bindings (`fl.`, `con.`), Crate-Namespaces (`glam::`, `wgpu::`, `egui::`) und automatische `&` / `&mut` / `^`-Vorschläge bei Borrow-Parametern.
- **Sprach- & CLI-Verbesserungen**
  - Verkettete Methodenaufrufe (`s.trim().to_lower()`).
  - `ecs.set(ent, var)` akzeptiert Struct-Variablen und Struct-Literale.
  - Erweiterte `str`- & `Vec`-Methoden (`to_lower`, `to_upper`, `ends_with`, `len`, `is_empty`, `pop`, `clear`).
  - `assert(cond)` und `assert_eq(a, b)` mit sauberer Fehlererfassung für `striv test`.
  - `striv check <file>` lädt Imports & `tweak`-Globals vor der Diagnose (`OK: ...`, Exit 0/1).
  - Rekursives `striv test <file_or_dir>` führt alle `fn test_*()` via JIT aus.

---

## Quickstart

```bash
striv new mein_projekt
cd mein_projekt
striv run src/main.strv
```

### Beispiel (Rust-Stil)

```striv
struct Ship {
    x: float = 0.0,
    vx: float = 10.0,
}

fn step(s: &mut Ship, dt: float) {
    s.x = s.x + s.vx * dt
}

fn main() {
    let mut ship = Ship { x: 0.0, vx: 25.0 }
    step(&mut ship, 2.0)
    print(ship.x)
    // Output: >> 50
}
```

### StrivEcs 4.0 (Archetype ECS)

```striv
struct Position { x: float, y: float }
struct Velocity { vx: float, vy: float }

fn main() {
    let ecs = Ecs::new()
    let e = ecs.spawn()
    let pos = Position { x: 1.0, y: 2.0 }
    ecs.set(e, pos)
    ecs.set(e, Velocity { vx: 3.0, vy: 4.0 })

    query (mut p: Position, v: Velocity) in ecs {
        p.x = p.x + v.vx
        p.y = p.y + v.vy
    }
}
```

### Cargo-Crates (`striv.toml`)

```toml
[package]
name = "mein_projekt"
syntax = "rust" # oder "odin"

[dependencies]
glam = "0.34"
wgpu = "30"
egui = "0.37"
winit = "0.30"
```

Beim Start von `striv run` / `striv dev` / `striv sync` erzeugt **Bindgen 2.0** automatisch `.striv-host/striv_host_bridge.dll` sowie `striv_bridge_meta.json` für den LSP.

---

## CLI-Referenz

| Befehl | Beschreibung |
| :--- | :--- |
| `striv new <name>` | Erstellt ein neues Projekt mit `striv.toml`, `src/main.strv` und Beispiel-Test. |
| `striv run <file>` | Kompiliert und startet eine `.strv`-Datei per Cranelift-JIT. |
| `striv dev <file>` | Watcher + Live-Tweak-Dashboard (`http://localhost:4040`) + universelle Live-Reload-Slots. |
| `striv check <file>` | Prüft Syntax & Typen inkl. aller importierten Module und `tweak`-Globals (Exit 0/1). |
| `striv test <file_or_dir>` | Sucht rekursiv `fn test_*()`-Funktionen, führt sie im JIT aus und wertet `assert`/`assert_eq` aus. |
| `striv fmt <file>` | Formatiert `.strv`-Dateien im konfigurierten Dialekt (`rust` / `odin`). |
| `striv sync` | Scannt `striv.toml` und baut die Cargo-Crate-Bridge + LSP-Metadaten neu. |
| `striv lsp` | Startet den Language Server (Semantic Tokens, Hover, Completion, Diagnostics). |
| `striv build <file>` | Erzeugt ein Release-Build. |

---

## Installation (v1.6.0)

1. **`striv.exe`** aus den [GitHub Releases](https://github.com/GamingChelsea/Striv/releases/tag/v1.6.0) herunterladen und in deinen `PATH` legen.
2. **VS Code:** `striv-vscode-ext.zip` entpacken oder installieren (Semantic Highlighting + LSP).
3. **Zed:** `striv-zed-ext.zip` als Extension installieren (`tree-sitter-rust` Grammar + `striv lsp`).

### Aus dem Quellcode bauen

```bash
git clone https://github.com/GamingChelsea/Striv.git
cd Striv
cargo build --release -p striv-cli
```

Das Binary liegt unter `target/release/striv-cli.exe` (Windows) bzw. `target/release/striv-cli`.
