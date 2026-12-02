import { useCallback, useState } from 'react'
import { Moon, Sun } from 'lucide-react'
import { CliPage } from './pages/CliPage'
import { DocsPage } from './pages/DocsPage'
import { EcsPage } from './pages/EcsPage'
import { HomePage } from './pages/HomePage'
import { ReferencePage } from './pages/ReferencePage'
import { DialectMode, LangMode, ThemeMode, tr } from './types/docs'

type PageId = 'home' | 'docs' | 'ecs' | 'ref' | 'cli'

function initialPage(): PageId {
  const h = window.location.hash.replace('#', '').split('/')[0]
  if (h === 'docs' || h === 'ecs' || h === 'ref' || h === 'cli') return h
  return 'home'
}

export function App() {
  const [page, setPage] = useState<PageId>(initialPage)
  const [dialect, setDialect] = useState<DialectMode>(() =>
    localStorage.getItem('striv_docs_dialect') === 'odin' ? 'odin' : 'rust',
  )
  const [theme, setTheme] = useState<ThemeMode>(() =>
    localStorage.getItem('striv_docs_theme') === 'light' ? 'light' : 'dark',
  )
  const [lang, setLang] = useState<LangMode>(() =>
    localStorage.getItem('striv_docs_lang') === 'en' ? 'en' : 'de',
  )

  const navigate = useCallback((next: PageId) => {
    setPage(next)
    window.history.replaceState(null, '', `#${next}`)
    window.scrollTo({ top: 0, behavior: 'auto' })
  }, [])

  const isDark = theme === 'dark'
  const navBtn = (id: PageId, label: string) => {
    const active = page === id
    return (
      <button
        key={id}
        onClick={() => navigate(id)}
        className={`rounded-md px-3 py-1.5 text-sm font-medium transition-colors ${
          active
            ? 'bg-emerald-500/15 text-emerald-500'
            : isDark
              ? 'text-zinc-400 hover:text-zinc-100'
              : 'text-zinc-600 hover:text-zinc-900'
        }`}
      >
        {label}
      </button>
    )
  }

  return (
    <div className={isDark ? 'min-h-screen bg-zinc-950 text-zinc-100' : 'min-h-screen bg-zinc-50 text-zinc-900'}>
      <header
        className={`sticky top-0 z-30 border-b backdrop-blur ${
          isDark ? 'border-zinc-800 bg-zinc-950/90' : 'border-zinc-200 bg-white/90'
        }`}
      >
        <div className="mx-auto flex h-14 max-w-6xl items-center justify-between px-4">
          <div className="flex items-center gap-6">
            <button onClick={() => navigate('home')} className="flex items-center gap-2 font-bold tracking-tight">
              <span className="inline-flex h-6 w-6 items-center justify-center rounded bg-emerald-600 text-xs font-bold text-white">
                S
              </span>
              <span>Striv</span>
              <span className="rounded bg-emerald-500/15 px-1.5 py-0.5 font-mono text-[11px] text-emerald-500">
                v1.5.3
              </span>
            </button>
            <nav className="hidden items-center gap-1 sm:flex">
              {navBtn('home', tr(lang, 'Start', 'Start'))}
              {navBtn('docs', 'Docs')}
              {navBtn('ecs', 'ECS')}
              {navBtn('ref', tr(lang, 'Built-ins & Crates', 'Built-ins & Crates'))}
              {navBtn('cli', tr(lang, 'CLI & Config', 'CLI & Config'))}
            </nav>
          </div>

          <div className="flex items-center gap-2 text-xs">
            <button
              onClick={() => {
                const next = dialect === 'rust' ? 'odin' : 'rust'
                setDialect(next)
                localStorage.setItem('striv_docs_dialect', next)
              }}
              className={`rounded border px-2 py-1 font-mono ${
                isDark ? 'border-zinc-800 hover:bg-zinc-900' : 'border-zinc-200 hover:bg-zinc-100'
              }`}
            >
              {dialect === 'rust' ? 'Rust' : 'Odin'}
            </button>
            <button
              onClick={() => {
                const next = lang === 'de' ? 'en' : 'de'
                setLang(next)
                localStorage.setItem('striv_docs_lang', next)
              }}
              className={`rounded border px-2 py-1 font-mono ${
                isDark ? 'border-zinc-800 hover:bg-zinc-900' : 'border-zinc-200 hover:bg-zinc-100'
              }`}
            >
              {lang.toUpperCase()}
            </button>
            <button
              onClick={() => {
                const next = isDark ? 'light' : 'dark'
                setTheme(next)
                localStorage.setItem('striv_docs_theme', next)
              }}
              className={`rounded border p-1.5 ${
                isDark ? 'border-zinc-800 hover:bg-zinc-900' : 'border-zinc-200 hover:bg-zinc-100'
              }`}
              aria-label="Toggle theme"
            >
              {isDark ? <Sun className="h-3.5 w-3.5" /> : <Moon className="h-3.5 w-3.5" />}
            </button>
            <a
              href="https://github.com/GamingChelsea/Striv"
              target="_blank"
              rel="noreferrer"
              className={`hidden rounded border px-2.5 py-1 font-medium sm:inline-block ${
                isDark ? 'border-zinc-800 hover:bg-zinc-900' : 'border-zinc-200 hover:bg-zinc-100'
              }`}
            >
              GitHub
            </a>
          </div>
        </div>
      </header>

      <main className="mx-auto max-w-6xl px-4">
        {page === 'home' && <HomePage dialect={dialect} theme={theme} lang={lang} onNavigate={navigate} />}
        {page === 'docs' && <DocsPage dialect={dialect} theme={theme} lang={lang} />}
        {page === 'ecs' && <EcsPage dialect={dialect} theme={theme} lang={lang} />}
        {page === 'ref' && <ReferencePage dialect={dialect} theme={theme} lang={lang} />}
        {page === 'cli' && <CliPage dialect={dialect} theme={theme} lang={lang} />}
      </main>

      <footer className={`mt-16 border-t py-6 text-center text-xs ${isDark ? 'border-zinc-800 text-zinc-500' : 'border-zinc-200 text-zinc-500'}`}>
        Striv v1.5.3 · Cranelift JIT · StrivEcs 4.0 · Bindgen 2.0
      </footer>
    </div>
  )
}

export default App
