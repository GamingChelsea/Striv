import { ArrowRight, Cpu, Layers, Package, Zap } from 'lucide-react'
import { CodeBlock } from '../components/CodeBlock'
import { DialectMode, LangMode, ThemeMode, tr } from '../types/docs'

interface HomePageProps {
  dialect: DialectMode
  theme: ThemeMode
  lang: LangMode
  onNavigate: (page: 'home' | 'docs' | 'ecs' | 'cli') => void
}

export function HomePage({ dialect, theme, lang, onNavigate }: HomePageProps) {
  const isDark = theme === 'dark'
  const cardCls = isDark
    ? 'border-zinc-800 bg-zinc-900/60 hover:border-zinc-700'
    : 'border-zinc-200 bg-white hover:border-zinc-300'
  const mutedCls = isDark ? 'text-zinc-400' : 'text-zinc-600'

  const pillars = [
    {
      icon: Zap,
      title: tr(lang, 'No GC, No Lifetimes', 'Kein GC, keine Lifetimes'),
      desc: tr(
        lang,
        '&T / &mut T borrows checked statically. Every { ... } block frees local strings and vecs at }.',
        '&T / &mut T Borrows werden statisch geprüft. Jeder { ... }-Block gibt Strings & Vecs bei } frei.',
      ),
    },
    {
      icon: Layers,
      title: 'StrivEcs 4.0',
      desc: tr(
        lang,
        'True Archetype ECS (ArchetypeTable) with query caching, typed relationships, and lifecycle events.',
        'Echtes Archetype-ECS (ArchetypeTable) mit Query-Caching, Beziehungen und Lifecycle-Events.',
      ),
    },
    {
      icon: Package,
      title: tr(lang, 'Rust Crates via Bindgen 2.0', 'Rust Crates via Bindgen 2.0'),
      desc: tr(
        lang,
        'Add glam, wgpu, winit, or egui to striv.toml and call them directly with autocomplete.',
        'glam, wgpu, winit oder egui in striv.toml eintragen und direkt mit Autocomplete aufrufen.',
      ),
    },
    {
      icon: Cpu,
      title: tr(lang, 'Zero-Restart Hot-Reload', 'Zero-Restart Hot-Reload'),
      desc: tr(
        lang,
        'striv dev re-JITs on save and atomically swaps live wgpu/winit callbacks in ~116 ms.',
        'striv dev kompiliert beim Speichern neu und tauscht laufende wgpu/winit-Callbacks in ~116 ms.',
      ),
    },
  ]

  const benchmarks = [
    { name: 'space_sim (wgpu + egui + glam)', jit: '116 ms', exec: '60+ FPS', note: tr(lang, 'Live callback hot-reload (window stays open)', 'Live Callback Hot-Reload (Fenster bleibt offen)'), pct: 75 },
    { name: 'borrow_demo.strv (glam::)', jit: '17.3 ms', exec: '275 µs', note: tr(lang, '&T / &mut T borrows + Rust glam crate', '&T / &mut T Borrows + Rust glam Crate'), pct: 25 },
    { name: 'comprehensive_suite.strv', jit: '8.58 ms', exec: '1.37 ms', note: tr(lang, '12 tests: generics, structs, enums, units', '12 Tests: Generics, Structs, Enums, Units'), pct: 18 },
    { name: 'ecs_and_rust_test.strv', jit: '2.93 ms', exec: '1.55 ms', note: tr(lang, 'StrivEcs 4.0 parallel query (1,000 entities)', 'StrivEcs 4.0 Parallel-Query (1.000 Entities)'), pct: 12 },
  ]

  return (
    <div className="space-y-16 py-8">
      {/* Hero */}
      <section className="grid gap-10 lg:grid-cols-2 lg:items-center">
        <div className="space-y-5">
          <div className="inline-flex items-center gap-2 rounded-full border border-emerald-500/30 bg-emerald-500/10 px-3 py-1 text-xs font-medium text-emerald-500">
            Cranelift JIT · StrivEcs 4.0 · Bindgen 2.0
          </div>
          <h1 className="text-4xl font-bold tracking-tight sm:text-5xl">
            {tr(
              lang,
              'Systems & Game Code without GC or Lifetimes.',
              'System- & Game-Code ohne GC und Lifetimes.',
            )}
          </h1>
          <p className={`text-base leading-relaxed sm:text-lg ${mutedCls}`}>
            {tr(
              lang,
              'Striv compiles to native x86_64 in milliseconds, embeds an Archetype ECS, and lets you call Rust crates like wgpu, winit, egui, and glam directly.',
              'Striv kompiliert in Millisekunden zu nativem x86_64, bringt ein echtes Archetype-ECS mit und bindet Rust-Crates wie wgpu, winit, egui und glam direkt an.',
            )}
          </p>
          <div className="flex flex-wrap gap-3 pt-1">
            <button
              onClick={() => onNavigate('docs')}
              className="inline-flex items-center gap-2 rounded-lg bg-emerald-600 px-4 py-2.5 text-sm font-semibold text-white hover:bg-emerald-500"
            >
              {tr(lang, 'Read Docs', 'Docs lesen')}
              <ArrowRight className="h-4 w-4" />
            </button>
            <button
              onClick={() => onNavigate('ecs')}
              className={`rounded-lg border px-4 py-2.5 text-sm font-semibold ${cardCls}`}
            >
              StrivEcs 4.0
            </button>
            <a
              href="https://github.com/GamingChelsea/Striv/releases/tag/v1.5.3"
              target="_blank"
              rel="noreferrer"
              className={`rounded-lg border px-4 py-2.5 text-sm font-semibold ${cardCls}`}
            >
              Download v1.5.3
            </a>
          </div>
        </div>

        <div>
          <CodeBlock
            dialect={dialect}
            theme={theme}
            filename="hello_glam.strv"
            code={`fn zoom(c: &mut Cam, factor: float) {
    c.dist = c.dist * factor
}

fn main() -> int {
    print("Hello")
    // Output: >> Hello

    let mut vp = Bytes::new()
    let ok = glam::look_to_perspective_vp(
        0.0, 0.0, 2000.0, 0.0, 0.0, -1.0,
        1.047, 1.777, 0.5, vp
    )
    print("ok={ok}, bytes={vp.len()}")
    // Output: >> ok=0, bytes=64
    return 0
}`}
            odinCode={`zoom :: proc(c: ^Cam, factor: float) {
    c.dist = c.dist * factor
}

main :: proc() -> int {
    print("Hello")
    // Output: >> Hello

    vp := Bytes::new()
    ok := glam::look_to_perspective_vp(
        0.0, 0.0, 2000.0, 0.0, 0.0, -1.0,
        1.047, 1.777, 0.5, vp
    )
    print("ok={ok}, bytes={vp.len()}")
    // Output: >> ok=0, bytes=64
    return 0
}`}
          />
        </div>
      </section>

      {/* 4 Pillars */}
      <section className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        {pillars.map((p) => {
          const Icon = p.icon
          return (
            <div key={p.title} className={`rounded-xl border p-5 transition-colors ${cardCls}`}>
              <Icon className="mb-3 h-5 w-5 text-emerald-500" />
              <h3 className="mb-1.5 font-semibold">{p.title}</h3>
              <p className={`text-sm leading-relaxed ${mutedCls}`}>{p.desc}</p>
            </div>
          )
        })}
      </section>

      {/* Benchmarks */}
      <section className="space-y-4">
        <div>
          <h2 className="text-2xl font-bold tracking-tight">
            {tr(lang, 'Benchmarks (Windows x64, Cranelift JIT)', 'Benchmarks (Windows x64, Cranelift JIT)')}
          </h2>
          <p className={`mt-1 text-sm ${mutedCls}`}>
            {tr(
              lang,
              'Measured directly with striv.exe run / striv.exe dev in release mode.',
              'Direkt gemessen mit striv.exe run / striv.exe dev im Release-Modus.',
            )}
          </p>
        </div>

        <div className={`overflow-hidden rounded-xl border ${isDark ? 'border-zinc-800' : 'border-zinc-200'}`}>
          <table className="w-full text-left text-sm">
            <thead className={isDark ? 'bg-zinc-900 text-zinc-300' : 'bg-zinc-100 text-zinc-700'}>
              <tr>
                <th className="px-4 py-3 font-semibold">{tr(lang, 'Benchmark', 'Benchmark')}</th>
                <th className="px-4 py-3 font-semibold">{tr(lang, 'Compile / Swap', 'Compile / Swap')}</th>
                <th className="px-4 py-3 font-semibold">{tr(lang, 'Execution', 'Ausführung')}</th>
                <th className="hidden px-4 py-3 font-semibold md:table-cell">{tr(lang, 'Details', 'Details')}</th>
              </tr>
            </thead>
            <tbody className={isDark ? 'divide-y divide-zinc-800 bg-zinc-950' : 'divide-y divide-zinc-200 bg-white'}>
              {benchmarks.map((b) => (
                <tr key={b.name}>
                  <td className="px-4 py-3 font-mono text-xs font-medium">{b.name}</td>
                  <td className="px-4 py-3 font-mono text-emerald-500">{b.jit}</td>
                  <td className="px-4 py-3 font-mono">{b.exec}</td>
                  <td className={`hidden px-4 py-3 md:table-cell ${mutedCls}`}>{b.note}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>
    </div>
  )
}
