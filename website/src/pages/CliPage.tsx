import { LangMode, tr } from '../types/docs'

interface Props {
  lang: LangMode
  isDark: boolean
}

export function CliPage({ lang, isDark }: Props) {
  const card = isDark ? 'border-zinc-800 bg-zinc-900/60' : 'border-zinc-200 bg-white'
  const muted = isDark ? 'text-zinc-400' : 'text-zinc-600'

  return (
    <div className="space-y-8 py-6">
      <header className="space-y-2">
        <h1 className="text-3xl font-bold tracking-tight">CLI & Config (v1.6.0)</h1>
        <p className={muted}>
          {tr(
            lang,
            'Alle Befehle der Striv-CLI sowie die Projektkonfiguration über striv.toml.',
            'All Striv CLI commands and project configuration via striv.toml.',
          )}
        </p>
      </header>

      <section className={`rounded-xl border p-5 space-y-3 ${card}`}>
        <h2 className="text-lg font-semibold">Befehle</h2>
        <div className="overflow-x-auto">
          <table className="w-full text-left text-sm">
            <thead className={muted}>
              <tr className={`border-b ${isDark ? 'border-zinc-800' : 'border-zinc-200'}`}>
                <th className="py-2 pr-4">Befehl</th>
                <th className="py-2">Zweck</th>
              </tr>
            </thead>
            <tbody className="font-mono text-xs">
              <tr className={`border-b ${isDark ? 'border-zinc-800/60' : 'border-zinc-200/60'}`}>
                <td className="py-2 pr-4 text-emerald-500">striv new &lt;name&gt;</td>
                <td className={`py-2 font-sans ${muted}`}>Neues Projekt inkl. <code>striv.toml</code> und Beispiel-Test.</td>
              </tr>
              <tr className={`border-b ${isDark ? 'border-zinc-800/60' : 'border-zinc-200/60'}`}>
                <td className="py-2 pr-4 text-emerald-500">striv run &lt;file&gt;</td>
                <td className={`py-2 font-sans ${muted}`}>Kompiliert &amp; startet per Cranelift-JIT.</td>
              </tr>
              <tr className={`border-b ${isDark ? 'border-zinc-800/60' : 'border-zinc-200/60'}`}>
                <td className="py-2 pr-4 text-emerald-500">striv dev &lt;file&gt;</td>
                <td className={`py-2 font-sans ${muted}`}>Watcher, Live-Tweak-Dashboard (:4040) und universelle Live-Reload-Slots.</td>
              </tr>
              <tr className={`border-b ${isDark ? 'border-zinc-800/60' : 'border-zinc-200/60'}`}>
                <td className="py-2 pr-4 text-emerald-500">striv check &lt;file&gt;</td>
                <td className={`py-2 font-sans ${muted}`}>Import- &amp; Tweak-aware Syntax-/Typprüfung (Exit 0/1).</td>
              </tr>
              <tr className={`border-b ${isDark ? 'border-zinc-800/60' : 'border-zinc-200/60'}`}>
                <td className="py-2 pr-4 text-emerald-500">striv test &lt;file_or_dir&gt;</td>
                <td className={`py-2 font-sans ${muted}`}>Rekursiver JIT-Test-Runner für <code>fn test_*()</code> mit <code>assert_eq</code>.</td>
              </tr>
              <tr className={`border-b ${isDark ? 'border-zinc-800/60' : 'border-zinc-200/60'}`}>
                <td className="py-2 pr-4 text-emerald-500">striv fmt &lt;file&gt;</td>
                <td className={`py-2 font-sans ${muted}`}>Formatter für Rust- und Odin-Dialekt.</td>
              </tr>
              <tr>
                <td className="py-2 pr-4 text-emerald-500">striv sync / lsp / build</td>
                <td className={`py-2 font-sans ${muted}`}>Bridge neu bauen / Language Server starten / Release-Build.</td>
              </tr>
            </tbody>
          </table>
        </div>
      </section>

      <section className={`rounded-xl border p-5 space-y-3 ${card}`}>
        <h2 className="text-lg font-semibold">Editor-Extensions (v1.6.0)</h2>
        <p className={`text-sm ${muted}`}>
          {tr(
            lang,
            'Sowohl VS Code als auch Zed nutzen striv lsp mit vollständigem Semantic Highlighting (15 Token-Typen, 4 Modifikatoren) und Autocomplete für query-Bindings und Crate-Namespaces.',
            'Both VS Code and Zed use striv lsp with full semantic highlighting (15 token types, 4 modifiers) and autocomplete for query bindings and crate namespaces.',
          )}
        </p>
      </section>
    </div>
  )
}
