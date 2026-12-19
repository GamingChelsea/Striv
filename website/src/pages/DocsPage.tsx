import { DialectMode, LangMode, tr } from '../types/docs'

interface Props {
  dialect: DialectMode
  lang: LangMode
  isDark: boolean
}

export function DocsPage({ dialect, lang, isDark }: Props) {
  const card = isDark ? 'border-zinc-800 bg-zinc-900/60' : 'border-zinc-200 bg-white'
  const muted = isDark ? 'text-zinc-400' : 'text-zinc-600'

  const Code = ({ rust, odin }: { rust: string; odin?: string }) => (
    <pre className={`overflow-x-auto rounded-lg border p-3.5 font-mono text-xs leading-relaxed ${isDark ? 'border-zinc-800 bg-zinc-950' : 'border-zinc-200 bg-zinc-100'}`}>
      <code>{dialect === 'odin' && odin ? odin : rust}</code>
    </pre>
  )

  return (
    <div className="space-y-8 py-6">
      <header className="space-y-2">
        <h1 className="text-3xl font-bold tracking-tight">
          {tr(lang, 'Sprach-Dokumentation (v1.6.0)', 'Language Documentation (v1.6.0)')}
        </h1>
        <p className={muted}>
          {tr(
            lang,
            'Alle Beispiele passen sich oben über den Rust/Odin-Schalter automatisch an.',
            'All examples automatically follow the Rust/Odin dialect toggle in the header.',
          )}
        </p>
      </header>

      <section className={`rounded-xl border p-5 space-y-3 ${card}`}>
        <h2 className="text-lg font-semibold">1. Hello World & fn main()</h2>
        <p className={`text-sm ${muted}`}>
          {tr(
            lang,
            'fn main() braucht keinen Rückgabetyp mehr — kein zwangsweises -> int oder return 0.',
            'fn main() requires no return type — no mandatory -> int or return 0.',
          )}
        </p>
        <Code
          rust={`fn main() {
    print("Hello Striv 1.6")
    // Output: >> Hello Striv 1.6
}`}
          odin={`main :: proc() {
    print("Hello Striv 1.6")
    // Output: >> Hello Striv 1.6
}`}
        />
      </section>

      <section className={`rounded-xl border p-5 space-y-3 ${card}`}>
        <h2 className="text-lg font-semibold">2. Variablen, Konstanten & Tweaks</h2>
        <Code
          rust={`const GRAVITY = 9.81
tweak speed = 10

fn main() {
    let name = "Striv"
    let mut score = 0
    score += speed
    print(score)
    // Output: >> 10
}`}
          odin={`GRAVITY :: 9.81
tweak speed = 10

main :: proc() {
    name := "Striv"
    score := 0
    score += speed
    print(score)
    // Output: >> 10
}`}
        />
      </section>

      <section className={`rounded-xl border p-5 space-y-3 ${card}`}>
        <h2 className="text-lg font-semibold">3. Borrows (&T, &mut T, ^T) & {`{}`} RAII-Scopes</h2>
        <p className={`text-sm ${muted}`}>
          {tr(
            lang,
            'Keine Garbage Collection und keine Lifetime-Annotationen. Block-lokale Strings und Vecs werden am Blockende deterministisch freigegeben.',
            'No garbage collector and no lifetime annotations. Block-local strings and vecs are freed deterministically when leaving their block.',
          )}
        </p>
        <Code
          rust={`struct Camera { zoom: float = 1.0 }

fn zoom_in(cam: &mut Camera) {
    cam.zoom = cam.zoom * 1.5
}

fn main() {
    let mut cam = Camera { zoom: 2.0 }
    zoom_in(&mut cam)
    print(cam.zoom)
    // Output: >> 3
}`}
          odin={`Camera :: struct { zoom: float = 1.0 }

zoom_in :: proc(cam: ^Camera) {
    cam.zoom = cam.zoom * 1.5
}

main :: proc() {
    cam := Camera { zoom = 2.0 }
    zoom_in(^cam)
    print(cam.zoom)
    // Output: >> 3
}`}
        />
      </section>

      <section className={`rounded-xl border p-5 space-y-3 ${card}`}>
        <h2 className="text-lg font-semibold">4. Verkettete Methoden & Assertions (neu in 1.6)</h2>
        <Code
          rust={`fn test_math() {
    let x = 20 + 22
    assert(x > 0)
    assert_eq(x, 42)
}

fn main() {
    let s = "  Warp 10  "
    let t = s.trim()
    assert_eq(t.len(), 7)
    // Output: (exit 0)
}`}
        />
      </section>

      <section className={`rounded-xl border p-5 space-y-3 ${card}`}>
        <h2 className="text-lg font-semibold">5. Module mit use</h2>
        <Code
          rust={`use math_utils

fn main() {
    print(add(2, 3))
    // Output: >> 5
}`}
        />
        <p className={`text-xs ${muted}`}>
          {tr(
            lang,
            'striv check lädt seit v1.6.0 alle importierten Module und deren tweak-Globals automatisch vor der Prüfung.',
            'Since v1.6.0, striv check automatically loads imported modules and their tweak globals before validating.',
          )}
        </p>
      </section>
    </div>
  )
}
