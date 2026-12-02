import { CodeBlock } from '../components/CodeBlock'
import { DialectMode, LangMode, ThemeMode, tr } from '../types/docs'

interface DocsPageProps {
  dialect: DialectMode
  theme: ThemeMode
  lang: LangMode
}

export function DocsPage({ dialect, theme, lang }: DocsPageProps) {
  const isDark = theme === 'dark'
  const muted = isDark ? 'text-zinc-400' : 'text-zinc-600'
  const tocLink = isDark
    ? 'text-zinc-400 hover:text-zinc-100'
    : 'text-zinc-600 hover:text-zinc-900'

  const sections = [
    { id: 'hello', label: tr(lang, '1. Hello & Variables', '1. Hello & Variablen') },
    { id: 'borrows', label: tr(lang, '2. Borrows & { } Regions', '2. Borrows & { } Regions') },
    { id: 'structs', label: tr(lang, '3. Structs & Functions', '3. Structs & Funktionen') },
    { id: 'control', label: tr(lang, '4. Control Flow & Match', '4. Kontrollfluss & Match') },
    { id: 'concurrency', label: tr(lang, '5. Concurrency & Defer', '5. Concurrency & Defer') },
    { id: 'crates', label: tr(lang, '6. Rust Crates (Bindgen 2.0)', '6. Rust Crates (Bindgen 2.0)') },
    { id: 'hotreload', label: tr(lang, '7. Live Hot-Reload', '7. Live Hot-Reload') },
  ]

  return (
    <div className="grid gap-10 py-8 lg:grid-cols-[200px_1fr]">
      <aside className="hidden lg:block">
        <nav className="sticky top-20 space-y-2 text-sm">
          <div className={`mb-3 text-xs font-semibold uppercase tracking-wider ${muted}`}>
            {tr(lang, 'On this page', 'Auf dieser Seite')}
          </div>
          {sections.map((s) => (
            <a key={s.id} href={`#${s.id}`} className={`block py-1 transition-colors ${tocLink}`}>
              {s.label}
            </a>
          ))}
        </nav>
      </aside>

      <div className="min-w-0 space-y-12">
        <section id="hello" className="space-y-4">
          <h2 className="text-2xl font-bold tracking-tight">
            {tr(lang, '1. Hello & Variables', '1. Hello & Variablen')}
          </h2>
          <p className={`text-sm leading-relaxed ${muted}`}>
            {tr(
              lang,
              'Variables are immutable by default. Use mut for reassignment, const for compile-time constants, and tweak for live-editable values.',
              'Variablen sind standardmäßig unveränderlich. Nutze mut für Zuweisungen, const für Compile-Time-Konstanten und tweak für Live-Werte.',
            )}
          </p>
          <CodeBlock
            dialect={dialect}
            theme={theme}
            filename="hello.strv"
            code={`print("Hello")
// Output: >> Hello

let x = 10
let mut y = 20
y += x
print("y = {y}")
// Output: >> y = 30`}
            odinCode={`print("Hello")
// Output: >> Hello

x := 10
y := 20
y += x
print("y = {y}")
// Output: >> y = 30`}
          />
        </section>

        <section id="borrows" className="space-y-4">
          <h2 className="text-2xl font-bold tracking-tight">
            {tr(lang, '2. Borrows (&T / &mut T / ^T) & { ... } Regions', '2. Borrows (&T / &mut T / ^T) & { ... } Regions')}
          </h2>
          <p className={`text-sm leading-relaxed ${muted}`}>
            {tr(
              lang,
              'Pass &T (or ^T) for read-only borrows and &mut T for mutable borrows without lifetime annotations. Every { ... } block isolates local variables and frees heap strings/vecs deterministically at }.',
              'Übergib &T (oder ^T) für Read-Only-Borrows und &mut T für mutierbare Borrows ohne Lifetime-Annotationen. Jeder { ... }-Block isoliert lokale Variablen und gibt Strings/Vecs bei } deterministisch frei.',
            )}
          </p>
          <CodeBlock
            dialect={dialect}
            theme={theme}
            filename="borrows.strv"
            code={`struct Cam { dist: float = 4000.0 }

fn show(c: &Cam) {
    print("dist={c.dist}")
}

fn zoom(c: &mut Cam, f: float) {
    c.dist = c.dist * f
}

fn main() {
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
}`}
            odinCode={`Cam :: struct { dist: float = 4000.0 }

show :: proc(c: ^Cam) {
    print("dist={c.dist}")
}

main :: proc() {
    cam := Cam { dist: 4000.0 }
    show(^cam)
    // Output: >> dist=4000
}`}
          />
        </section>

        <section id="structs" className="space-y-4">
          <h2 className="text-2xl font-bold tracking-tight">
            {tr(lang, '3. Structs & Functions', '3. Structs & Funktionen')}
          </h2>
          <p className={`text-sm leading-relaxed ${muted}`}>
            {tr(
              lang,
              'Structs use C-compatible layouts on Cranelift StackSlots and support default field values.',
              'Structs nutzen C-kompatible Layouts auf Cranelift-StackSlots und unterstützen Default-Werte.',
            )}
          </p>
          <CodeBlock
            dialect={dialect}
            theme={theme}
            filename="structs.strv"
            code={`struct Ship {
    x: float = 0.0,
    hp: int = 100,
}

fn damage(s: &mut Ship, dmg: int) {
    s.hp -= dmg
}

fn main() {
    let mut s = Ship { x: 10.0 }
    damage(&mut s, 15)
    print("hp={s.hp}")
    // Output: >> hp=85
}`}
            odinCode={`Ship :: struct {
    x: float = 0.0,
    hp: int = 100,
}

damage :: proc(s: ^Ship, dmg: int) {
    s.hp -= dmg
}

main :: proc() {
    s := Ship { x: 10.0 }
    damage(^s, 15)
    print("hp={s.hp}")
    // Output: >> hp=85
}`}
          />
        </section>

        <section id="control" className="space-y-4">
          <h2 className="text-2xl font-bold tracking-tight">
            {tr(lang, '4. Control Flow, Enums & Match', '4. Kontrollfluss, Enums & Match')}
          </h2>
          <CodeBlock
            dialect={dialect}
            theme={theme}
            filename="control.strv"
            code={`enum Mode { Orbit, Burn }

let m = Mode::Burn
match m {
    Mode::Orbit => print("coasting"),
    Mode::Burn => print("engines on"),
}
// Output: >> engines on

let mut sum = 0
for i in 0..4 {
    sum += i
}
print("sum={sum}")
// Output: >> sum=6`}
            odinCode={`Mode :: enum { Orbit, Burn }

m := Mode::Burn
match m {
    Mode::Orbit => print("coasting"),
    Mode::Burn => print("engines on"),
}
// Output: >> engines on

sum := 0
for i in 0..4 {
    sum += i
}
print("sum={sum}")
// Output: >> sum=6`}
          />
        </section>

        <section id="concurrency" className="space-y-4">
          <h2 className="text-2xl font-bold tracking-tight">
            {tr(lang, '5. Concurrency (concurrent, shared, lock, defer)', '5. Concurrency (concurrent, shared, lock, defer)')}
          </h2>
          <p className={`text-sm leading-relaxed ${muted}`}>
            {tr(
              lang,
              'concurrent { spawn ... } runs tasks in a structured task group that joins at }. shared + lock protects mutable state across threads without Arc<Mutex<T>>.',
              'concurrent { spawn ... } startet Tasks in einer strukturierten Task-Group, die bei } automatisch wartet. shared + lock schützt Zustand ohne Arc<Mutex<T>>.',
            )}
          </p>
          <CodeBlock
            dialect={dialect}
            theme={theme}
            filename="concurrency.strv"
            code={`defer print("cleanup at scope exit")

let mut total = 0
for i in 0..3 {
    total += 1
}
print("total={total}")
// Output: >> total=3
// Output: >> cleanup at scope exit`}
            odinCode={`defer print("cleanup at scope exit")

total := 0
for i in 0..3 {
    total += 1
}
print("total={total}")
// Output: >> total=3
// Output: >> cleanup at scope exit`}
          />
        </section>

        <section id="crates" className="space-y-4">
          <h2 className="text-2xl font-bold tracking-tight">
            {tr(lang, '4. Rust Crates (Bindgen 2.0)', '4. Rust Crates (Bindgen 2.0)')}
          </h2>
          <p className={`text-sm leading-relaxed ${muted}`}>
            {tr(
              lang,
              'List crates in striv.toml. striv run and striv dev build .striv-host/striv_host_bridge.dll automatically and expose them to both JIT and LSP.',
              'Trage Crates in striv.toml ein. striv run und striv dev bauen .striv-host/striv_host_bridge.dll automatisch und stellen sie JIT und LSP bereit.',
            )}
          </p>
          <CodeBlock
            dialect={dialect}
            theme={theme}
            filename="glam_demo.strv"
            code={`let mut vp = Bytes::new()
let ok = glam::look_to_perspective_vp(
    0.0, 0.0, 2000.0,
    0.0, 0.0, -1.0,
    1.047, 1.777, 0.5,
    vp
)
print("ok={ok}, bytes={vp.len()}")
// Output: >> ok=0, bytes=64`}
            odinCode={`vp := Bytes::new()
ok := glam::look_to_perspective_vp(
    0.0, 0.0, 2000.0,
    0.0, 0.0, -1.0,
    1.047, 1.777, 0.5,
    vp
)
print("ok={ok}, bytes={vp.len()}")
// Output: >> ok=0, bytes=64`}
          />
        </section>

        <section id="hotreload" className="space-y-4">
          <h2 className="text-2xl font-bold tracking-tight">
            {tr(lang, '7. Getting Started & Zero-Restart Hot-Reload', '7. Getting Started & Zero-Restart Hot-Reload')}
          </h2>
          <p className={`text-sm leading-relaxed ${muted}`}>
            {tr(
              lang,
              '1) Create a project with striv new my_app. 2) Add crates to striv.toml. 3) Run striv dev src/main.strv. Keep your Ecs handle in tweak g_ecs = 0 and initialize GPU/UI resources once in on_winit_init. Whenever you save any .strv file, Striv re-JITs and atomically swaps on_winit_key, on_winit_mouse_btn, on_winit_mouse_move, on_winit_scroll, and on_winit_redraw (~116 ms) without closing the window.',
              '1) Projekt mit striv new my_app anlegen. 2) Crates in striv.toml eintragen. 3) striv dev src/main.strv starten. Halte deinen Ecs-Handle in tweak g_ecs = 0 und lege GPU-/UI-Ressourcen einmalig in on_winit_init an. Bei jedem Speichern einer .strv-Datei kompiliert Striv neu und tauscht on_winit_key, on_winit_mouse_btn, on_winit_mouse_move, on_winit_scroll und on_winit_redraw atomar aus (~116 ms), ohne das Fenster zu schließen.',
            )}
          </p>
          <CodeBlock
            dialect={dialect}
            theme={theme}
            filename="hot_reload_app.strv"
            code={`tweak g_ecs = 0

fn on_winit_init(ctx: int) -> int {
    // Runs once when the window opens
    return 0
}

fn on_winit_redraw(ctx: int) -> int {
    // Hot-swapped live on every Ctrl+S in striv dev!
    return 0
}

fn main() {
    g_ecs = Ecs::new()
    WinitApp::run("My App", 1280, 720, 0, on_winit_init, on_winit_key, on_winit_mouse_btn, on_winit_mouse_move, on_winit_scroll, on_winit_redraw)
}`}
            odinCode={`tweak g_ecs = 0

on_winit_init :: proc(ctx: int) -> int {
    // Läuft einmalig beim Fensterstart
    return 0
}

on_winit_redraw :: proc(ctx: int) -> int {
    // Wird bei jedem Ctrl+S in striv dev live ausgetauscht!
    return 0
}

main :: proc() {
    g_ecs = Ecs::new()
    WinitApp::run("My App", 1280, 720, 0, on_winit_init, on_winit_key, on_winit_mouse_btn, on_winit_mouse_move, on_winit_scroll, on_winit_redraw)
}`}
          />
        </section>
      </div>
    </div>
  )
}
