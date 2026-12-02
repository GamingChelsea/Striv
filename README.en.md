# Striv

A fast, memory-safe systems & game programming language powered by **Cranelift JIT** — no garbage collector, no `'a` lifetimes, with a built-in **Archetype ECS (StrivEcs 4.0)**, direct **Rust crate integration (Bindgen 2.0)**, and **zero-restart live hot-reload**.

- **Docs & Reference:** https://gamingchelsea.github.io/Striv/
- **Windows Release (`striv.exe` + LSP + VS Code / Zed Extensions):** https://github.com/GamingChelsea/Striv/releases/tag/v1.5.5

---

## Why Striv

```striv
print("Hello")
// Output: >> Hello
```

- **No GC, no `'a` lifetimes:** `&T`, `&mut T` (Rust-style) or `^T` (Odin-style) are checked statically; every `{ ... }` block is an automatic RAII region that frees local strings/vecs deterministically at `}`.
- **True Archetype ECS (StrivEcs 4.0):** Components live in dense `ArchetypeTable` columns with query caching, typed relationships (`add_rel`, `rel_target`), lifecycle events (`was_added`, `was_removed`), and optional `mark_sparse(Comp)`.
- **Use Rust crates directly (Bindgen 2.0):** Add any crate to `striv.toml` (`wgpu`, `winit`, `egui`, `glam`, `rand`, …) — `striv` automatically generates `SlotMap` handles, `impl` methods, `enum` constants, and `Result`/`&str` adapters (plus curated high-level wrappers for `wgpu`/`winit`/`egui`/`glam`).
- **Zero-restart hot-reload (`striv dev`):** Saving any `.strv` file re-JITs and atomically swaps live `wgpu`/`winit` callbacks without closing the window.

---

## Quick Examples (with Output)

### 1. `&T` / `&mut T` Borrows & Automatic `{ ... }` Regions

```striv
struct Cam { dist: float = 4000.0 }

fn show(c: &Cam) {
    print("dist={c.dist}")
}

fn zoom(c: &mut Cam, f: float) {
    c.dist = c.dist * f
}

fn main() -> int {
    let mut cam = Cam { dist: 4000.0 }
    show(&cam)
    // Output: >> dist=4000

    zoom(&mut cam, 0.5)
    show(&cam)
    // Output: >> dist=2000

    {
        let tmp = "freed at }"
        print(tmp)
        // Output: >> freed at }
    }
    return 0
}
```

### 2. Calling Rust Crates Directly (`glam` in `striv.toml`)

```striv
let mut vp = Bytes::new()
let ok = glam::look_to_perspective_vp(0.0, 0.0, 2000.0, 0.0, 0.0, -1.0, 1.047, 1.777, 0.5, vp)
print("ok={ok}, bytes={vp.len()}")
// Output: >> ok=0, bytes=64
```

### 3. StrivEcs 4.0 (Archetype ECS)

```striv
struct Pos { x: float = 0.0, y: float = 0.0 }
struct Vel { vx: float = 10.0, vy: 0.0 }

fn main() -> int {
    let mut ecs = Ecs::new()
    let e = ecs.spawn()
    ecs.set(e, Pos { x: 0.0, y: 0.0 })
    ecs.set(e, Vel { vx: 10.0, vy: 0.0 })

    query (mut p: Pos, v: Vel) in ecs {
        p.x += v.vx
        print("x={p.x}")
    }
    // Output: >> x=10
    return 0
}
```

---

## CLI & `striv.toml` Settings

| Command | Description |
| :--- | :--- |
| `striv run <file.strv>` | Syncs `striv.toml` crates, compiles via Cranelift JIT, and runs immediately |
| `striv dev <file.strv>` | Live watcher with **zero-restart hot-reload** (swaps `wgpu`/`winit` callbacks in-place) |
| `striv fmt <file.strv>` | Formats code according to `striv.toml` (`syntax` & `braces`) |
| `striv new <name> [--rust\|--odin]` | Creates a new project with `striv.toml` |
| `striv sync` | Builds the `.striv-host` bridge from `striv.toml` |
| `striv lsp` | Starts the Language Server (`glam::` autocomplete, auto-`&` borrow hints, hover, diagnostics) |

**`striv.toml`:**

```toml
[package]
name = "my_app"
version = "0.1.0"
syntax = "rust"        # "rust" | "odin"
braces = "same_line"   # "same_line" | "next_line"

[dependencies]
glam = "0.34.3"
wgpu = "30.0.2"
winit = "0.30.13"
egui = { version = "0.37.0", features = ["default_fonts"] }
```

---

## Benchmarks (Windows x64, Cranelift JIT)

| Scenario | Measured |
| :--- | :--- |
| JIT compile (small module, e.g. `borrow_demo.strv`) | **~2 – 18 ms** |
| Execution (`glam::look_to_perspective_vp` + borrows) | **~275 µs** |
| `wgpu` + `winit` + `egui` live hot-reload (`striv dev`) | **~116 ms** (window stays open) |
| `StrivEcs 4.0` archetype query | dense `ArchetypeTable` column iteration + query caching |

---

## Installation

1. Download **`striv.exe`** (and optionally **`striv-vscode-ext.zip`** / **`striv-zed-ext.zip`**) from [GitHub Release v1.5.5](https://github.com/GamingChelsea/Striv/releases/tag/v1.5.5).
2. Place `striv.exe` on your system `PATH` so editors can launch `striv lsp`.
