# Striv

Eine schnelle, speichersichere System- und Game-Programmiersprache auf Basis von **Cranelift JIT** — ohne Garbage Collector, ohne `'a`-Lifetimes, mit eingebautem **Archetype-ECS (StrivEcs 4.0)**, direkter **Rust-Crate-Integration (Bindgen 2.0)** und **Zero-Restart Live-Hot-Reload**.

- **Docs & Referenz:** https://gamingchelsea.github.io/Striv/
- **Windows Release (`striv.exe` + LSP + VS Code / Zed Extensions):** https://github.com/GamingChelsea/Striv/releases/tag/v1.5.5

---

## Was Striv anders macht

```striv
print("Hello")
// Output: >> Hello
```

- **Kein GC, keine `'a`-Lifetimes:** `&T`, `&mut T` (Rust-Stil) oder `^T` (Odin-Stil) werden statisch geprüft; jeder `{ ... }`-Block ist automatisch eine RAII-Region, die lokale Strings/Vecs bei `}` deterministisch freigibt.
- **Echtes Archetype-ECS (StrivEcs 4.0):** Komponenten liegen dicht in `ArchetypeTable`-Spalten mit Query-Caching, Typ-Beziehungen (`add_rel`, `rel_target`), Lifecycle-Events (`was_added`, `was_removed`) und optionalem `mark_sparse(Comp)`.
- **Rust Crates direkt nutzen (Bindgen 2.0):** Dependencies einfach in `striv.toml` eintragen (`wgpu`, `winit`, `egui`, `glam`, `rand`, …) — `striv` generiert für beliebige Crates automatisch `SlotMap`-Handles, `impl`-Methoden, `enum`-Konstanten und `Result`/`&str`-Adapter (plus kuratierte High-Level-Wrapper für `wgpu`/`winit`/`egui`/`glam`).
- **Zero-Restart Hot-Reload (`striv dev`):** Beim Speichern einer `.strv`-Datei kompiliert `striv dev` per JIT neu und tauscht laufende `wgpu`/`winit`-Callbacks atomar aus, **ohne das Fenster zu schließen**.

---

## Kurze Beispiele (mit Output)

### 1. `&T` / `&mut T` Borrows & automatische `{ ... }`-Regions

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

### 2. Rust Crates direkt aufrufen (`glam` in `striv.toml`)

```striv
let mut vp = Bytes::new()
let ok = glam::look_to_perspective_vp(0.0, 0.0, 2000.0, 0.0, 0.0, -1.0, 1.047, 1.777, 0.5, vp)
print("ok={ok}, bytes={vp.len()}")
// Output: >> ok=0, bytes=64
```

### 3. StrivEcs 4.0 (Archetype-ECS)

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

## CLI & `striv.toml` Einstellungen

| Befehl | Beschreibung |
| :--- | :--- |
| `striv run <file.strv>` | Synchronisiert `striv.toml`-Crates, kompiliert per Cranelift JIT und führt sofort aus |
| `striv dev <file.strv>` | Live-Watcher mit **Zero-Restart Hot-Reload** (tauscht `wgpu`/`winit`-Callbacks im laufenden Fenster) |
| `striv fmt <file.strv>` | Formatiert Code gemäß `striv.toml` (`syntax` & `braces`) |
| `striv new <name> [--rust\|--odin]` | Erstellt ein neues Projekt mit `striv.toml` |
| `striv sync` | Baut die `.striv-host`-Bridge aus `striv.toml` |
| `striv lsp` | Startet den Language Server (Autocomplete für `glam::`, Auto-`&` bei Borrows, Hover, Diagnostics) |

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

## Benchmarks (gemessen auf Windows x64, Cranelift JIT)

| Szenario | Messwert |
| :--- | :--- |
| JIT-Kompilierung (kleines Modul, z. B. `borrow_demo.strv`) | **~2 – 18 ms** |
| Ausführungszeit (`glam::look_to_perspective_vp` + Borrows) | **~275 µs** |
| `wgpu` + `winit` + `egui` Live-Hot-Reload (`striv dev`) | **~116 ms** (ohne Fenster-Neustart) |
| `StrivEcs 4.0` Archetype-Query | dichte Spalten-Iteration (`ArchetypeTable`) + Query-Caching |

---

## Installation

1. Lade im [GitHub Release v1.5.5](https://github.com/GamingChelsea/Striv/releases/tag/v1.5.5) **`striv.exe`** (und optional **`striv-vscode-ext.zip`** / **`striv-zed-ext.zip`**) herunter.
2. Lege `striv.exe` in deinen System-`PATH`, damit Editoren `striv lsp` automatisch starten können.
