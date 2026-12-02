import { CodeBlock } from '../components/CodeBlock'
import { DialectMode, LangMode, ThemeMode, tr } from '../types/docs'

interface CliPageProps {
  dialect: DialectMode
  theme: ThemeMode
  lang: LangMode
}

export function CliPage({ dialect, theme, lang }: CliPageProps) {
  const isDark = theme === 'dark'
  const muted = isDark ? 'text-zinc-400' : 'text-zinc-600'

  const cmds = [
    ['striv run <file.strv>', tr(lang, 'Syncs striv.toml crates, JIT-compiles, and runs immediately', 'Synchronisiert striv.toml-Crates, kompiliert per JIT und startet sofort')],
    ['striv dev <file.strv>', tr(lang, 'Live watcher with zero-restart wgpu/winit callback hot-reload', 'Live-Watcher mit Zero-Restart wgpu/winit Callback-Hot-Reload')],
    ['striv fmt <file.strv>', tr(lang, 'Formats source according to striv.toml (syntax & braces)', 'Formatiert Code gemäß striv.toml (syntax & braces)')],
    ['striv new <name> [--rust|--odin]', tr(lang, 'Scaffolds a new Striv project with striv.toml', 'Erstellt ein neues Striv-Projekt mit striv.toml')],
    ['striv sync', tr(lang, 'Builds the .striv-host native bridge from striv.toml', 'Baut die native .striv-host-Bridge aus striv.toml')],
    ['striv lsp', tr(lang, 'Starts the Language Server (glam:: autocomplete, auto-&, hover)', 'Startet den Language Server (glam:: Autocomplete, Auto-&, Hover)')],
  ]

  return (
    <div className="space-y-12 py-8">
      <section className="space-y-4">
        <h1 className="text-3xl font-bold tracking-tight">
          {tr(lang, 'CLI & Configuration', 'CLI & Konfiguration')}
        </h1>
        <p className={`text-sm ${muted}`}>
          {tr(
            lang,
            'Everything runs from a single striv.exe binary. Place it on your PATH so VS Code and Zed can launch striv lsp automatically.',
            'Alles läuft über eine einzige striv.exe. Lege sie in deinen PATH, damit VS Code und Zed striv lsp automatisch starten können.',
          )}
        </p>

        <div className={`overflow-hidden rounded-xl border ${isDark ? 'border-zinc-800' : 'border-zinc-200'}`}>
          <table className="w-full text-left text-sm">
            <thead className={isDark ? 'bg-zinc-900 text-zinc-300' : 'bg-zinc-100 text-zinc-700'}>
              <tr>
                <th className="px-4 py-3 font-semibold">{tr(lang, 'Command', 'Befehl')}</th>
                <th className="px-4 py-3 font-semibold">{tr(lang, 'Description', 'Beschreibung')}</th>
              </tr>
            </thead>
            <tbody className={isDark ? 'divide-y divide-zinc-800 bg-zinc-950' : 'divide-y divide-zinc-200 bg-white'}>
              {cmds.map(([cmd, desc]) => (
                <tr key={cmd}>
                  <td className="px-4 py-3 font-mono text-xs font-medium text-emerald-500">{cmd}</td>
                  <td className={`px-4 py-3 ${muted}`}>{desc}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </section>

      <section className="space-y-4">
        <h2 className="text-2xl font-bold tracking-tight">striv.toml</h2>
        <p className={`text-sm ${muted}`}>
          {tr(
            lang,
            'Configure dialect (rust or odin), brace style (same_line or next_line) for striv fmt, and Rust crate dependencies.',
            'Konfiguriere Dialekt (rust oder odin), Klammerstil (same_line oder next_line) für striv fmt und Rust-Crate-Dependencies.',
          )}
        </p>
        <CodeBlock
          dialect={dialect}
          theme={theme}
          filename="striv.toml"
          code={`[package]
name = "space_sim"
version = "0.2.0"
syntax = "rust"        # "rust" | "odin"
braces = "same_line"   # "same_line" | "next_line"

[dependencies]
glam = "0.34.3"
wgpu = "30.0.2"
winit = "0.30.13"
egui = { version = "0.37.0", features = ["default_fonts"] }`}
        />
      </section>
    </div>
  )
}
