# Striv v1.6.0 (Vibe coded)

**Striv** is a memory-safe, JIT-compiled systems and simulation language (Cranelift) with **no garbage collector** and **no `'a` lifetime annotations**. It features switchable **Rust & Odin syntax**, a built-in **archetype ECS (StrivEcs 4.0)**, **Universal Bindgen 2.0** for Cargo crates, and **live reload** straight from the CLI.

- **Documentation (Live):** https://gamingchelsea.github.io/Striv/
- **Releases & Downloads (`v1.6.0`):** https://github.com/GamingChelsea/Striv/releases/tag/v1.6.0
- **German README:** [README.de.md](README.de.md)

---

## What's New in v1.6.0

- **Universal Bindgen 2.0 (`striv-bindgen-2.0-v10`)**
  - Tracks real public access paths (`pub mod` + `pub use` including glob re-exports) instead of emitting blind `crate::Item` references.
  - Filters out `#[cfg(feature = ...)]`, `#[doc(hidden)]`, `unsafe fn`, generic functions/methods, and generic/lifetime structs.
  - Supports `String` / `&str` (`'s'` ABI), `Option<...>`, and `Result<...>` return types plus `ArgKind::OwnedStr` and safe `Handle` / `HandleRef` borrowing without double `RefCell` borrows.
- **Universal Live-Reload Slots (`striv dev`)**
  - Removed the `winit`-specific hot-swap workaround (`HOT_KEY_CB` … `striv_hot_swap_winit_callbacks`).
  - `lang_runtime` exposes a thread-safe function slot table (`set_live_reload_enabled`, `get_or_create_fn_slot`, `update_fn_slot`); `striv dev` compiles edits via `try_compile_program` and calls `jit.publish_live_slots()`.
- **LSP Semantic Highlighting**
  - Full `textDocument/semanticTokens/full` support (15 token types, 4 modifiers) for VS Code and Zed.
  - Autocomplete for `query` bindings (`fl.`, `con.`), crate namespaces (`glam::`, `wgpu::`, `egui::`), and automatic `&` / `&mut` / `^` suggestions for borrowed parameters.
- **Language & CLI Ergonomics**
  - Chained method call syntax (`s.trim().to_lower()`).
  - `ecs.set(ent, var)` now accepts struct variables as well as struct literals.
  - Additional core `str` & `Vec` methods (`to_lower`, `to_upper`, `ends_with`, `len`, `is_empty`, `pop`, `clear`).
  - `assert(cond)` and `assert_eq(a, b)` built-ins with clean failure reporting for `striv test`.
  - `striv check <file>` loads imports and `tweak` globals before running diagnostics (`OK: ...`, exit 0/1).
  - Recursive `striv test <file_or_dir>` discovers and runs all `fn test_*()` functions via JIT.

---

## Quickstart

```bash
striv new my_app
cd my_app
striv run src/main.strv
```

### Example (Rust Style)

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

### Cargo Crates (`striv.toml`)

```toml
[package]
name = "my_app"
syntax = "rust" # or "odin"

[dependencies]
glam = "0.34"
wgpu = "30"
egui = "0.37"
winit = "0.30"
```

When you run `striv run`, `striv dev`, or `striv sync`, **Bindgen 2.0** automatically generates `.striv-host/striv_host_bridge.dll` and `striv_bridge_meta.json` for the LSP.

---

## CLI Reference

| Command | Description |
| :--- | :--- |
| `striv new <name>` | Scaffolds a new project with `striv.toml`, `src/main.strv`, and a sample test. |
| `striv run <file>` | Compiles and runs a `.strv` file with the Cranelift JIT. |
| `striv dev <file>` | File watcher + live tweak dashboard (`http://localhost:4040`) + universal live-reload slots. |
| `striv check <file>` | Checks syntax and types including imported modules and `tweak` globals (exit 0/1). |
| `striv test <file_or_dir>` | Recursively runs all `fn test_*()` functions via JIT and checks `assert`/`assert_eq`. |
| `striv fmt <file>` | Formats `.strv` files in the configured dialect (`rust` / `odin`). |
| `striv sync` | Scans `striv.toml` and rebuilds the Cargo crate bridge + LSP metadata. |
| `striv lsp` | Starts the Language Server (semantic tokens, hover, completion, diagnostics). |
| `striv build <file>` | Produces a release build. |

---

## Installation (v1.6.0)

1. Download **`striv.exe`** from [GitHub Releases](https://github.com/GamingChelsea/Striv/releases/tag/v1.6.0) and add it to your `PATH`.
2. **VS Code:** Install `striv-vscode-ext.zip` (semantic highlighting + LSP).
3. **Zed:** Install `striv-zed-ext.zip` (`tree-sitter-rust` grammar + `striv lsp`).

### Build from Source

```bash
git clone https://github.com/GamingChelsea/Striv.git
cd Striv
cargo build --release -p striv-cli
```

The binary is placed at `target/release/striv-cli.exe` (Windows) or `target/release/striv-cli`.
