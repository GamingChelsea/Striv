import { ArrowRight, Download, Cpu, Layers, Zap, Terminal } from 'lucide-react'
import { DialectMode, LangMode, tr } from '../types/docs'

interface Props {
  dialect: DialectMode
  lang: LangMode
  isDark: boolean
  onNavigate: (page: 'docs' | 'ecs' | 'ref' | 'cli') => void
}

export function HomePage({ dialect, lang, isDark, onNavigate }: Props) {
  const card = isDark ? 'border-zinc-800 bg-zinc-900/60' : 'border-zinc-200 bg-white'
  const muted = isDark ? 'text-zinc-400' : 'text-zinc-600'

  const sampleRust = `struct Ship {
    x: float = 0.0,
    vx: float = 25.0,
}

fn step(s: &mut Ship, dt: float) {
    s.x = s.x + s.vx * dt
}

fn main() {
    let mut ship = Ship { x: 0.0, vx: 25.0 }
    step(&mut ship, 2.0)
    print(ship.x)
    // Output: >> 50
}`

  const sampleOdin = `Ship :: struct {
    x: float = 0.0,
    vx: float = 25.0,
}

step :: proc(s: ^Ship, dt: float) {
    s.x = s.x + s.vx * dt
}

main :: proc() {
    ship := Ship { x = 0.0, vx = 25.0 }
    step(^ship, 2.0)
    print(ship.x)
    // Output: >> 50
}`

  return (
    <div className="space-y-12 py-6">
      <section className="space-y-6">
        <div className="inline-flex items-center gap-2 rounded-full border border-emerald-500/30 bg-emerald-500/10 px-3 py-1 text-xs font-mono text-emerald-400">
          Striv v1.6.0 — Universal Bindgen v10 · Live-Reload Slots · Semantic Tokens
        </div>
        <h1 className="max-w-3xl text-4xl font-bold tracking-tight sm:text-5xl">
          {tr(
            lang,
            'Speichersicher, schnell und einfach — ohne GC und ohne Lifetimes.',
            'Memory-safe, fast, and simple — no GC and no lifetime annotations.',
          )}
        </h1>
        <p className={`max-w-2xl text-base leading-relaxed ${muted}`}>
          {tr(
            lang,
            'Striv 1.6 ist eine Cranelift-JIT-Sprache für Spiele, Simulationen und Tools. Umschaltbare Rust-/Odin-Syntax, echtes Archetype-ECS (StrivEcs 4.0), universelles Cargo-Bindgen und Live-Reload direkt aus der CLI.',
            'Striv 1.6 is a Cranelift JIT language for games, simulations, and tools. Switchable Rust/Odin syntax, a real archetype ECS (StrivEcs 4.0), universal Cargo bindgen, and live reload straight from the CLI.',
          )}
        </p>
        <div className="flex flex-wrap gap-3">
          <button
            onClick={() => onNavigate('docs')}
            className="inline-flex items-center gap-2 rounded-lg bg-emerald-600 px-4 py-2 text-sm font-medium text-white hover:bg-emerald-500"
          >
            {tr(lang, 'Docs lesen', 'Read Docs')} <ArrowRight className="h-4 w-4" />
          </button>
          <a
            href="https://github.com/GamingChelsea/Striv/releases/tag/v1.6.0"
            target="_blank"
            rel="noreferrer"
            className={`inline-flex items-center gap-2 rounded-lg border px-4 py-2 text-sm font-medium ${card}`}
          >
            <Download className="h-4 w-4" /> Release v1.6.0
          </a>
        </div>
      </section>

      <section className={`overflow-hidden rounded-xl border ${card}`}>
        <div className={`flex items-center justify-between border-b px-4 py-2 text-xs font-mono ${isDark ? 'border-zinc-800 bg-zinc-900' : 'border-zinc-200 bg-zinc-100'}`}>
          <span>main.strv ({dialect === 'rust' ? 'Rust-Dialekt' : 'Odin-Dialekt'})</span>
          <span className="text-emerald-500">striv run main.strv</span>
        </div>
        <pre className="overflow-x-auto p-4 font-mono text-sm leading-relaxed">
          <code>{dialect === 'rust' ? sampleRust : sampleOdin}</code>
        </pre>
      </section>

      <section className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <div className={`rounded-xl border p-4 space-y-2 ${card}`}>
          <Cpu className="h-5 w-5 text-emerald-500" />
          <h3 className="font-semibold">Bindgen 2.0 (v10)</h3>
          <p className={`text-sm ${muted}`}>
            {tr(
              lang,
              'Public-Path-Tracking, cfg/doc/unsafe-Filter, String/Option/Result-Codegen ohne doppelte RefCell-Borrows.',
              'Public-path tracking, cfg/doc/unsafe filtering, and String/Option/Result codegen without double RefCell borrows.',
            )}
          </p>
        </div>
        <div className={`rounded-xl border p-4 space-y-2 ${card}`}>
          <Zap className="h-5 w-5 text-emerald-500" />
          <h3 className="font-semibold">Live-Reload Slots</h3>
          <p className={`text-sm ${muted}`}>
            {tr(
              lang,
              'Universelle Slot-Tabelle in lang_runtime statt winit-Workaround — sauberer Reload mit try_compile_program.',
              'Universal slot table in lang_runtime replacing the winit workaround — clean reloads via try_compile_program.',
            )}
          </p>
        </div>
        <div className={`rounded-xl border p-4 space-y-2 ${card}`}>
          <Layers className="h-5 w-5 text-emerald-500" />
          <h3 className="font-semibold">StrivEcs 4.0</h3>
          <p className={`text-sm ${muted}`}>
            {tr(
              lang,
              'Archetype-Tabellen mit Query-Caching, opt-in Sparse-Sets und ecs.set(ent, var) für Variablen & Literale.',
              'Archetype tables with query caching, opt-in sparse sets, and ecs.set(ent, var) for variables & literals.',
            )}
          </p>
        </div>
        <div className={`rounded-xl border p-4 space-y-2 ${card}`}>
          <Terminal className="h-5 w-5 text-emerald-500" />
          <h3 className="font-semibold">CLI & LSP</h3>
          <p className={`text-sm ${muted}`}>
            {tr(
              lang,
              'Semantic Tokens (15 Typen), striv check (import-aware), rekursives striv test mit assert_eq.',
              'Semantic tokens (15 types), import-aware striv check, and recursive striv test with assert_eq.',
            )}
          </p>
        </div>
      </section>

      <section className={`rounded-xl border p-5 space-y-3 ${card}`}>
        <h2 className="text-lg font-semibold">{tr(lang, 'Benchmarks (Windows x64, Cranelift JIT)', 'Benchmarks (Windows x64, Cranelift JIT)')}</h2>
        <div className="overflow-x-auto">
          <table className="w-full text-left text-sm">
            <thead className={muted}>
              <tr className={`border-b ${isDark ? 'border-zinc-800' : 'border-zinc-200'}`}>
                <th className="py-2 pr-4">Test</th>
                <th className="py-2 pr-4">Zeit</th>
                <th className="py-2">Hinweis</th>
              </tr>
            </thead>
            <tbody className="font-mono text-xs">
              <tr className={`border-b ${isDark ? 'border-zinc-800/60' : 'border-zinc-200/60'}`}>
                <td className="py-2 pr-4">borrow_demo (glam Mat4 + RAII)</td>
                <td className="py-2 pr-4 text-emerald-500">94.4 µs</td>
                <td className={`py-2 font-sans ${muted}`}>JIT-Ausführung inkl. Bridge-Aufruf</td>
              </tr>
              <tr className={`border-b ${isDark ? 'border-zinc-800/60' : 'border-zinc-200/60'}`}>
                <td className="py-2 pr-4">Hot-Reload Callback Swap</td>
                <td className="py-2 pr-4 text-emerald-500">~43 ms</td>
                <td className={`py-2 font-sans ${muted}`}>Recompile + publish_live_slots()</td>
              </tr>
              <tr>
                <td className="py-2 pr-4">striv-syntax / lang-lsp / lang-bindgen Tests</td>
                <td className="py-2 pr-4 text-emerald-500">23 / 23 OK</td>
                <td className={`py-2 font-sans ${muted}`}>cargo test --quiet (0.02 s)</td>
              </tr>
            </tbody>
          </table>
        </div>
      </section>
    </div>
  )
}
