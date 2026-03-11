import { defineConfig, presetUno, presetAttributify, presetIcons } from 'unocss'

export default defineConfig({
  presets: [
    presetUno(),
    presetAttributify(),
    presetIcons({
      scale: 1.2,
      collections: {
        solar: () => import('@iconify-json/solar/icons.json').then(i => i.default),
      },
    }),
  ],
  theme: {
    colors: {
      primary: {
        50: '#eef2ff',
        100: '#e0e7ff',
        200: '#c7d2fe',
        300: '#a5b4fc',
        400: '#818cf8',
        500: '#6366f1',
        600: '#4f46e5',
        700: '#4338ca',
        800: '#3730a3',
        900: '#312e81',
        950: '#1e1b4b',
      },
    },
  },
  shortcuts: {
    // Glass surfaces — airi-style translucent layering
    'glass': 'bg-neutral-950/60 backdrop-blur-xl border border-neutral-800 rounded-xl shadow-sm',
    'glass-card': 'bg-neutral-950/50 backdrop-blur-sm border border-neutral-800/80 rounded-xl p-4 shadow-sm',
    'glass-hover': 'hover:bg-white/4 transition-colors duration-150',
    'glass-filter': 'bg-[rgba(0,0,0,0.3)] rounded-xl p-4',

    // Text hierarchy
    'text-muted': 'text-neutral-400',
    'text-heading': 'text-neutral-100 font-semibold',
    'text-dim': 'text-neutral-500',

    // Badges — airi-style: bg-{color}-500/15 + text-{color}-300 + border-{color}-500/30
    'badge': 'px-2 py-0.5 rounded-full text-xs font-medium inline-flex items-center gap-1 border',
    'badge-green': 'badge bg-emerald-500/15 text-emerald-300 border-emerald-500/30',
    'badge-blue': 'badge bg-blue-500/15 text-blue-300 border-blue-500/30',
    'badge-red': 'badge bg-red-500/15 text-red-300 border-red-500/30',
    'badge-yellow': 'badge bg-amber-500/15 text-amber-300 border-amber-500/30',
    'badge-gray': 'badge bg-neutral-400/15 text-neutral-300 border-neutral-500/30',
    'badge-purple': 'badge bg-violet-500/15 text-violet-300 border-violet-500/30',
    'badge-pink': 'badge bg-pink-500/15 text-pink-300 border-pink-500/30',
    'badge-orange': 'badge bg-orange-500/15 text-orange-300 border-orange-500/30',
    'badge-lime': 'badge bg-lime-500/15 text-lime-300 border-lime-500/30',

    // Buttons
    'btn-ghost': 'px-3 py-1.5 text-sm rounded-lg text-neutral-300 hover:bg-white/6 transition-colors duration-150',
    'btn-danger': 'px-3 py-1.5 text-sm rounded-lg bg-red-500/15 text-red-400 hover:bg-red-500/25 border border-red-500/30 transition-colors duration-150',
    'btn-primary': 'px-3 py-1.5 text-sm rounded-lg bg-primary-500/15 text-primary-400 hover:bg-primary-500/25 border border-primary-500/30 transition-colors duration-150',

    // Input fields
    'input-glass': 'w-full bg-white/4 border border-neutral-800 rounded-lg px-3 py-2 text-sm text-neutral-200 placeholder-neutral-500 outline-none focus:border-primary-500/40 focus:ring-1 focus:ring-primary-500/20 transition-all duration-150',

    // Data table
    'table-header': 'text-xs text-neutral-500 uppercase tracking-wider font-medium',
    'table-row': 'border-b border-neutral-800/50 hover:bg-white/3 transition-colors duration-100',
    'table-cell': 'px-4 py-2 tabular-nums',

    // Code / payload preview (airi-style)
    'code-block': 'rounded-lg bg-neutral-900/90 p-3 text-xs text-neutral-100 font-mono overflow-auto',
  },
})
