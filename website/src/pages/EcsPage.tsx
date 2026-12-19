import { LangMode, tr } from '../types/docs'

interface Props {
  lang: LangMode
  isDark: boolean
}

export function EcsPage({ lang, isDark }: Props) {
  const card = isDark ? 'border-zinc-800 bg-zinc-900/60' : 'border-zinc-200 bg-white'
  const muted = isDark ? 'text-zinc-400' : 'text-zinc-600'

  return (
    <div className="space-y-8 py-6">
      <header className="space-y-2">
        <h1 className="text-3xl font-bold tracking-tight">StrivEcs 4.0 (Archetype ECS)</h1>
        <p className={muted}>
          {tr(
            lang,
            'Echtes Archetype-ECS mit dichten Component-Spalten, Query-Caching und optionalem Sparse-Set (ecs.mark_sparse(Comp)).',
            'True archetype ECS with dense component columns, query caching, and opt-in sparse sets (ecs.mark_sparse(Comp)).',
          )}
        </p>
      </header>

      <section className={`rounded-xl border p-5 space-y-3 ${card}`}>
        <h2 className="text-lg font-semibold">{tr(lang, 'Entities & Komponenten (inkl. ecs.set(ent, var))', 'Entities & Components (incl. ecs.set(ent, var))')}</h2>
        <pre className={`overflow-x-auto rounded-lg border p-3.5 font-mono text-xs leading-relaxed ${isDark ? 'border-zinc-800 bg-zinc-950' : 'border-zinc-200 bg-zinc-100'}`}>
          <code>{`struct Position { x: float, y: float }
struct Velocity { vx: float, vy: float }

fn main() {
    let ecs = Ecs::new()
    let ship = ecs.spawn()

    // Neu in 1.6: Struct-Variablen direkt an ecs.set übergeben
    let start_pos = Position { x: 10.0, y: 20.0 }
    ecs.set(ship, start_pos)
    ecs.set(ship, Velocity { vx: 5.0, vy: -2.0 })

    query (mut p: Position, v: Velocity) in ecs {
        p.x = p.x + v.vx
        p.y = p.y + v.vy
    }
}`}</code>
        </pre>
      </section>

      <section className={`rounded-xl border p-5 space-y-3 ${card}`}>
        <h2 className="text-lg font-semibold">{tr(lang, 'Architektur', 'Architecture')}</h2>
        <ul className={`list-disc space-y-1.5 pl-5 text-sm ${muted}`}>
          <li>
            <strong>ArchetypeTable:</strong> Entities mit identischer Komponenten-Signatur liegen zusammenhängend im Speicher.
          </li>
          <li>
            <strong>Query-Caching:</strong> Wiederkehrende <code>query</code>-Iterationen laufen ohne erneute Signatur-Suche.
          </li>
          <li>
            <strong>Opt-in Sparse-Set:</strong> Für sehr häufig hinzugefügte/entfernte Marker-Komponenten via <code>ecs.mark_sparse(Comp)</code>.
          </li>
          <li>
            <strong>Parallele Queries:</strong> <code>parallel query (mut p: Position, v: Velocity) in ecs</code> nutzt Rayon-Chunks.
          </li>
        </ul>
      </section>
    </div>
  )
}
