import { LangMode, tr } from '../types/docs'

interface Props {
  lang: LangMode
  isDark: boolean
}

export function ReferencePage({ lang, isDark }: Props) {
  const card = isDark ? 'border-zinc-800 bg-zinc-900/60' : 'border-zinc-200 bg-white'
  const muted = isDark ? 'text-zinc-400' : 'text-zinc-600'

  return (
    <div className="space-y-8 py-6">
      <header className="space-y-2">
        <h1 className="text-3xl font-bold tracking-tight">Built-ins & Cargo Crates (Bindgen 2.0 v10)</h1>
        <p className={muted}>
          {tr(
            lang,
            'Übersicht der eingebauten Typen/Methoden und wie beliebige Cargo-Crates in striv.toml eingebunden werden.',
            'Overview of built-in types/methods and how to use Cargo crates via striv.toml.',
          )}
        </p>
      </header>

      <section className={`rounded-xl border p-5 space-y-3 ${card}`}>
        <h2 className="text-lg font-semibold">Core Built-ins (v1.6.0)</h2>
        <div className="overflow-x-auto">
          <table className="w-full text-left text-sm">
            <thead className={muted}>
              <tr className={`border-b ${isDark ? 'border-zinc-800' : 'border-zinc-200'}`}>
                <th className="py-2 pr-4">Typ / Modul</th>
                <th className="py-2">Methoden</th>
              </tr>
            </thead>
            <tbody className="font-mono text-xs">
              <tr className={`border-b ${isDark ? 'border-zinc-800/60' : 'border-zinc-200/60'}`}>
                <td className="py-2 pr-4 text-emerald-500">str</td>
                <td className="py-2">trim, to_lower, to_upper, contains, starts_with, ends_with, replace, len, is_empty, to_int, to_float</td>
              </tr>
              <tr className={`border-b ${isDark ? 'border-zinc-800/60' : 'border-zinc-200/60'}`}>
                <td className="py-2 pr-4 text-emerald-500">Vec</td>
                <td className="py-2">push, pop, len, is_empty, clear</td>
              </tr>
              <tr className={`border-b ${isDark ? 'border-zinc-800/60' : 'border-zinc-200/60'}`}>
                <td className="py-2 pr-4 text-emerald-500">Testing</td>
                <td className="py-2">assert(cond), assert_eq(a, b)</td>
              </tr>
              <tr>
                <td className="py-2 pr-4 text-emerald-500">I/O & Time</td>
                <td className="py-2">print(x), Time::now_ms(), File::read_to_string(path)</td>
              </tr>
            </tbody>
          </table>
        </div>
      </section>

      <section className={`rounded-xl border p-5 space-y-3 ${card}`}>
        <h2 className="text-lg font-semibold">Universal Bindgen 2.0 (`striv-bindgen-2.0-v10`)</h2>
        <p className={`text-sm ${muted}`}>
          {tr(
            lang,
            'Trage Cargo-Crates in striv.toml unter [dependencies] ein. striv sync / striv run / striv dev generieren automatisch .striv-host/striv_host_bridge.dll und striv_bridge_meta.json.',
            'Add Cargo crates under [dependencies] in striv.toml. striv sync / run / dev automatically generate .striv-host/striv_host_bridge.dll and striv_bridge_meta.json.',
          )}
        </p>
        <ul className={`list-disc space-y-1.5 pl-5 text-sm ${muted}`}>
          <li><strong>Public-Path-Tracking:</strong> scannt <code>pub mod</code> und <code>pub use</code> (inkl. Glob-Re-Exports) für gültige Pfade.</li>
          <li><strong>Automatische Filter:</strong> überspringt <code>#[cfg(feature = ...)]</code>, <code>#[doc(hidden)]</code>, <code>unsafe fn</code>, generische Funktionen und Lifetime-Structs.</li>
          <li><strong>Erweiterte Typen:</strong> <code>String</code>/<code>&amp;str</code> (<code>'s'</code>-ABI), <code>Option&lt;T&gt;</code>, <code>Result&lt;T, E&gt;</code> sowie sichere <code>SlotMap</code>-Handles ohne doppelten <code>RefCell</code>-Borrow.</li>
        </ul>
      </section>
    </div>
  )
}
