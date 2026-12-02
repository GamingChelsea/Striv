import { CodeBlock } from '../components/CodeBlock'
import { DialectMode, LangMode, ThemeMode, tr } from '../types/docs'

interface EcsPageProps {
  dialect: DialectMode
  theme: ThemeMode
  lang: LangMode
}

export function EcsPage({ dialect, theme, lang }: EcsPageProps) {
  const isDark = theme === 'dark'
  const muted = isDark ? 'text-zinc-400' : 'text-zinc-600'
  const tocLink = isDark
    ? 'text-zinc-400 hover:text-zinc-100'
    : 'text-zinc-600 hover:text-zinc-900'

  const sections = [
    { id: 'archetype', label: tr(lang, '1. Archetype Architecture', '1. Archetype-Architektur') },
    { id: 'entities', label: tr(lang, '2. Entities & Components', '2. Entities & Komponenten') },
    { id: 'queries', label: tr(lang, '3. Queries & Parallelism', '3. Queries & Parallelität') },
    { id: 'relations', label: tr(lang, '4. Relationships & Events', '4. Beziehungen & Events') },
  ]

  return (
    <div className="grid gap-10 py-8 lg:grid-cols-[200px_1fr]">
      <aside className="hidden lg:block">
        <nav className="sticky top-20 space-y-2 text-sm">
          <div className={`mb-3 text-xs font-semibold uppercase tracking-wider ${muted}`}>
            StrivEcs 4.0
          </div>
          {sections.map((s) => (
            <a key={s.id} href={`#${s.id}`} className={`block py-1 transition-colors ${tocLink}`}>
              {s.label}
            </a>
          ))}
        </nav>
      </aside>

      <div className="min-w-0 space-y-12">
        <section id="archetype" className="space-y-4">
          <h1 className="text-3xl font-bold tracking-tight">StrivEcs 4.0 (Archetype-ECS)</h1>
          <p className={`text-sm leading-relaxed ${muted}`}>
            {tr(
              lang,
              'Every unique set of components is stored in a dense ArchetypeTable with contiguous columns and query caching. Components that toggle every frame can optionally opt into sparse-set storage via ecs.mark_sparse(Comp).',
              'Jede Komponenten-Kombination liegt in einer dichten ArchetypeTable mit zusammenhängenden Spalten und Query-Caching. Häufig getoggelte Komponenten können optional per ecs.mark_sparse(Comp) als Sparse-Set markiert werden.',
            )}
          </p>
        </section>

        <section id="entities" className="space-y-4">
          <h2 className="text-2xl font-bold tracking-tight">
            {tr(lang, '2. Entities & Components', '2. Entities & Komponenten')}
          </h2>
          <CodeBlock
            dialect={dialect}
            theme={theme}
            filename="ecs_basics.strv"
            code={`struct Pos { x: float = 0.0, y: float = 0.0 }
struct Vel { vx: float = 10.0, vy: float = 0.0 }

fn main() -> int {
    let mut ecs = Ecs::new()
    let e = ecs.spawn()
    ecs.set(e, Pos { x: 0.0, y: 0.0 })
    ecs.set(e, Vel { vx: 10.0, vy: 0.0 })

    print("entities={ecs.entity_count()}, archetypes={ecs.archetype_count()}")
    // Output: >> entities=1, archetypes=1
    return 0
}`}
          />
        </section>

        <section id="queries" className="space-y-4">
          <h2 className="text-2xl font-bold tracking-tight">
            {tr(lang, '3. Queries & Parallel Queries', '3. Queries & Parallel-Queries')}
          </h2>
          <p className={`text-sm leading-relaxed ${muted}`}>
            {tr(
              lang,
              'Bind entity IDs with id: entity, mutate components with mut, and exclude tags with !Tag.',
              'Binde Entity-IDs mit id: entity, mutiere Komponenten mit mut und schließe Tags mit !Tag aus.',
            )}
          </p>
          <CodeBlock
            dialect={dialect}
            theme={theme}
            filename="ecs_query.strv"
            code={`query (id: entity, mut p: Pos, v: Vel, !Frozen) in ecs {
    p.x += v.vx
    p.y += v.vy
    print("entity {id} -> x={p.x}")
}
// Output: >> entity 1 -> x=10`}
          />
        </section>

        <section id="relations" className="space-y-4">
          <h2 className="text-2xl font-bold tracking-tight">
            {tr(lang, '4. Relationships & Lifecycle Events', '4. Beziehungen & Lifecycle-Events')}
          </h2>
          <CodeBlock
            dialect={dialect}
            theme={theme}
            filename="ecs_rel.strv"
            code={`ecs.add_rel(ship, Orbiting, earth)
if ecs.has_rel(ship, Orbiting) == 1 {
    let target = ecs.rel_target(ship, Orbiting)
    print("orbiting body={target}")
}
// Output: >> orbiting body=1`}
          />
        </section>
      </div>
    </div>
  )
}
