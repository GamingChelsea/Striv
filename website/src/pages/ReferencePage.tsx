import { CodeBlock } from '../components/CodeBlock'
import { DialectMode, LangMode, ThemeMode, tr } from '../types/docs'

interface ReferencePageProps {
  dialect: DialectMode
  theme: ThemeMode
  lang: LangMode
}

export function ReferencePage({ dialect, theme, lang }: ReferencePageProps) {
  const isDark = theme === 'dark'
  const muted = isDark ? 'text-zinc-400' : 'text-zinc-600'
  const tocLink = isDark ? 'text-zinc-400 hover:text-zinc-100' : 'text-zinc-600 hover:text-zinc-900'
  const tblWrap = `overflow-hidden rounded-xl border ${isDark ? 'border-zinc-800' : 'border-zinc-200'}`
  const tblHead = isDark ? 'bg-zinc-900 text-zinc-300' : 'bg-zinc-100 text-zinc-700'
  const tblBody = isDark ? 'divide-y divide-zinc-800 bg-zinc-950' : 'divide-y divide-zinc-200 bg-white'

  const sections = [
    { id: 'core', label: tr(lang, '1. Core & I/O', '1. Core & I/O') },
    { id: 'math', label: tr(lang, '2. Math Intrinsics', '2. Mathe-Intrinsics') },
    { id: 'strings', label: tr(lang, '3. String Methods', '3. String-Methoden') },
    { id: 'containers', label: tr(lang, '4. Vec & Bytes', '4. Vec & Bytes') },
    { id: 'crates', label: tr(lang, '5. Rust Crates (Bindgen 2.0)', '5. Rust Crates (Bindgen 2.0)') },
  ]

  const coreRows = [
    ['print("text {var}")', tr(lang, 'Prints formatted line to stdout with >> prefix', 'Gibt formatierte Zeile mit >> auf stdout aus')],
    ['assert(cond)', tr(lang, 'Panics if cond == 0 / false', 'Bricht mit Panic ab, falls cond == 0 / false')],
    ['to_int(x: float) -> int', tr(lang, 'Truncates float to 64-bit integer', 'Schneidet float zu 64-Bit-Integer ab')],
    ['fs::read_text(path: str) -> str', tr(lang, 'Reads UTF-8 file into String', 'Liest UTF-8-Datei in einen String')],
    ['Time::now_ms() -> int', tr(lang, 'Monotonic/epoch milliseconds', 'Aktuelle Millisekunden')],
    ['Time::sleep_ms(ms: int)', tr(lang, 'Sleeps current thread for ms', 'Pausiert den aktuellen Thread für ms')],
  ]

  const stringRows = [
    ['s.trim() -> str', tr(lang, 'Strips leading/trailing whitespace', 'Entfernt Leerzeichen am Anfang/Ende')],
    ['s.starts_with(pat) -> int', tr(lang, 'Returns 1 if s starts with pat, else 0', 'Gibt 1 zurück, wenn s mit pat beginnt')],
    ['s.contains(pat) -> int', tr(lang, 'Returns 1 if pat is in s, else 0', 'Gibt 1 zurück, wenn pat in s vorkommt')],
    ['s.replace(a, b) -> str', tr(lang, 'Replaces all occurrences of a with b', 'Ersetzt alle Vorkommen von a durch b')],
    ['s.to_int() -> int', tr(lang, 'Parses integer (0 on error)', 'Parst Integer (0 bei Fehler)')],
    ['s.to_float() -> float', tr(lang, 'Parses float (0.0 on error)', 'Parst Float (0.0 bei Fehler)')],
    ['a == b / a != b', tr(lang, 'UTF-8 value equality (striv_str_eq)', 'UTF-8-Inhaltsvergleich (striv_str_eq)')],
  ]

  const crateRows = [
    ['glam', 'glam::look_to_perspective_vp(ex, ey, ez, dx, dy, dz, fov, aspect, znear, out_bytes)', tr(lang, 'Writes 4x4 f32 View-Projection matrix (64 bytes)', 'Schreibt 4x4-f32 View-Projection-Matrix (64 Bytes)')],
    ['wgpu', 'wgpu::create_buffer / create_buffer_init / write_buffer / create_cam_bgl / create_cam_bg / create_line_pipeline / create_body_pipeline / begin_frame / cur_tex / cur_view / draw_scene / end_frame / width / height / scale_factor', tr(lang, 'Full wgpu 30 GPU pipeline & frame rendering', 'Komplette wgpu-30-GPU-Pipeline & Frame-Rendering')],
    ['egui', 'egui::new / render / wants_keyboard / panel_top / horizontal / label / monospace / separator / scroll_area / text_edit / console_input', tr(lang, 'Immediate-mode UI overlay (egui 0.37)', 'Immediate-Mode UI-Overlay (egui 0.37)')],
    ['winit', 'WinitApp::set_egui / WinitApp::run(title, w, h, egui, on_init, on_key, on_btn, on_move, on_scroll, on_redraw)', tr(lang, 'Window & event loop with zero-restart striv dev hot-swap', 'Fenster & Event-Loop mit Zero-Restart striv dev Hot-Swap')],
  ]

  return (
    <div className="grid gap-10 py-8 lg:grid-cols-[210px_1fr]">
      <aside className="hidden lg:block">
        <nav className="sticky top-20 space-y-2 text-sm">
          <div className={`mb-3 text-xs font-semibold uppercase tracking-wider ${muted}`}>
            {tr(lang, 'Built-ins & Crates', 'Built-ins & Crates')}
          </div>
          {sections.map((s) => (
            <a key={s.id} href={`#${s.id}`} className={`block py-1 transition-colors ${tocLink}`}>
              {s.label}
            </a>
          ))}
        </nav>
      </aside>

      <div className="min-w-0 space-y-12">
        <section id="core" className="space-y-4">
          <h1 className="text-3xl font-bold tracking-tight">
            {tr(lang, 'Built-ins & Rust Crates Reference', 'Built-ins & Rust-Crates Referenz')}
          </h1>
          <h2 className="text-xl font-semibold">1. Core &amp; I/O</h2>
          <div className={tblWrap}>
            <table className="w-full text-left text-sm">
              <thead className={tblHead}>
                <tr>
                  <th className="px-4 py-2.5 font-semibold">{tr(lang, 'Call', 'Aufruf')}</th>
                  <th className="px-4 py-2.5 font-semibold">{tr(lang, 'Description', 'Beschreibung')}</th>
                </tr>
              </thead>
              <tbody className={tblBody}>
                {coreRows.map(([c, d]) => (
                  <tr key={c}>
                    <td className="px-4 py-2.5 font-mono text-xs text-emerald-500">{c}</td>
                    <td className={`px-4 py-2.5 ${muted}`}>{d}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>

        <section id="math" className="space-y-4">
          <h2 className="text-2xl font-bold tracking-tight">2. Math Intrinsics</h2>
          <p className={`text-sm ${muted}`}>
            {tr(
              lang,
              'Compiled directly to native libm / Cranelift instructions: sin, cos, tan, asin, acos, atan, atan2(y, x), sinh, cosh, sqrt, abs, rem_euclid(a, b).',
              'Direkt als native libm- / Cranelift-Instruktionen kompiliert: sin, cos, tan, asin, acos, atan, atan2(y, x), sinh, cosh, sqrt, abs, rem_euclid(a, b).',
            )}
          </p>
          <CodeBlock
            dialect={dialect}
            theme={theme}
            filename="math.strv"
            code={`let r = sqrt(3.0 * 3.0 + 4.0 * 4.0)
let ang = atan2(1.0, 0.0)
print("r={r}, ang={ang}")
// Output: >> r=5, ang=1.5707963267948966`}
            odinCode={`r := sqrt(3.0 * 3.0 + 4.0 * 4.0)
ang := atan2(1.0, 0.0)
print("r={r}, ang={ang}")
// Output: >> r=5, ang=1.5707963267948966`}
          />
        </section>

        <section id="strings" className="space-y-4">
          <h2 className="text-2xl font-bold tracking-tight">3. String Methods</h2>
          <div className={tblWrap}>
            <table className="w-full text-left text-sm">
              <thead className={tblHead}>
                <tr>
                  <th className="px-4 py-2.5 font-semibold">{tr(lang, 'Method', 'Methode')}</th>
                  <th className="px-4 py-2.5 font-semibold">{tr(lang, 'Description', 'Beschreibung')}</th>
                </tr>
              </thead>
              <tbody className={tblBody}>
                {stringRows.map(([m, d]) => (
                  <tr key={m}>
                    <td className="px-4 py-2.5 font-mono text-xs text-emerald-500">{m}</td>
                    <td className={`px-4 py-2.5 ${muted}`}>{d}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <CodeBlock
            dialect={dialect}
            theme={theme}
            filename="strings.strv"
            code={`let raw = "  warp 100  "
let c = raw.trim()
if c.starts_with("warp ") == 1 {
    let arg = c.replace("warp ", "")
    let w = arg.to_int()
    print("warp={w}")
}
// Output: >> warp=100`}
            odinCode={`raw := "  warp 100  "
c := raw.trim()
if c.starts_with("warp ") == 1 {
    arg := c.replace("warp ", "")
    w := arg.to_int()
    print("warp={w}")
}
// Output: >> warp=100`}
          />
        </section>

        <section id="containers" className="space-y-4">
          <h2 className="text-2xl font-bold tracking-tight">4. Vec &amp; Bytes</h2>
          <CodeBlock
            dialect={dialect}
            theme={theme}
            filename="containers.strv"
            code={`let mut nums = [10, 20]
nums.push(30)
print("len={nums.len()}, last={nums[2]}")
// Output: >> len=3, last=30

let mut buf = Bytes::new()
buf.write_f32(1.5)
buf.write_u32(42)
print("bytes={buf.len()}")
// Output: >> bytes=8`}
            odinCode={`nums := [10, 20]
nums.push(30)
print("len={nums.len()}, last={nums[2]}")
// Output: >> len=3, last=30

buf := Bytes::new()
buf.write_f32(1.5)
buf.write_u32(42)
print("bytes={buf.len()}")
// Output: >> bytes=8`}
          />
        </section>

        <section id="crates" className="space-y-4">
          <h2 className="text-2xl font-bold tracking-tight">5. Rust Crates (Bindgen 2.0)</h2>
          <p className={`text-sm leading-relaxed ${muted}`}>
            {tr(
              lang,
              'You can add any Rust crate from crates.io to striv.toml under [dependencies]. striv sync / striv run automatically scans its pub fn and pub struct items into .striv-host/striv_host_bridge.dll and striv_bridge_meta.json (both glam::... and Glam::... work in JIT and LSP).',
              'Du kannst jede beliebige Rust-Crate von crates.io in striv.toml unter [dependencies] eintragen. striv sync / striv run scannt ihre pub fn- und pub struct-Einträge automatisch in .striv-host/striv_host_bridge.dll und striv_bridge_meta.json (sowohl glam::... als auch Glam::... funktionieren in JIT und LSP).',
            )}
          </p>
          <p className={`text-sm leading-relaxed ${muted}`}>
            {tr(
              lang,
              'Note: Generic crates work directly for C-compatible/primitive signatures. For complex lifetime/generic crates (wgpu, winit, egui, glam), Bindgen 2.0 additionally ships curated high-level wrappers:',
              'Hinweis: Beliebige Crates funktionieren direkt für C-kompatible/primitive Signaturen. Für komplexe Lifetime-/Generic-Crates (wgpu, winit, egui, glam) bringt Bindgen 2.0 zusätzlich kuratierte High-Level-Wrapper mit:',
            )}
          </p>
          <CodeBlock
            dialect={dialect}
            theme={theme}
            filename="striv.toml"
            code={`[dependencies]
rand = "0.8"          # beliebige crates.io Crate
glam = "0.34.3"       # + kuratierter High-Level-Wrapper
wgpu = "30.0.2"       # + kuratierter High-Level-Wrapper`}
          />
          <div className={tblWrap}>
            <table className="w-full text-left text-sm">
              <thead className={tblHead}>
                <tr>
                  <th className="px-4 py-2.5 font-semibold">Crate</th>
                  <th className="px-4 py-2.5 font-semibold">{tr(lang, 'Exported API', 'Exportierte API')}</th>
                  <th className="px-4 py-2.5 font-semibold">{tr(lang, 'Purpose', 'Zweck')}</th>
                </tr>
              </thead>
              <tbody className={tblBody}>
                {crateRows.map(([cr, api, desc]) => (
                  <tr key={cr}>
                    <td className="px-4 py-2.5 font-mono text-xs font-semibold text-emerald-500">{cr}</td>
                    <td className="px-4 py-2.5 font-mono text-xs">{api}</td>
                    <td className={`px-4 py-2.5 ${muted}`}>{desc}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      </div>
    </div>
  )
}
