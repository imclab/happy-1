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
    // Glass surfaces — layered depth
    'glass': 'bg-[rgba(18,18,24,0.8)] backdrop-blur-xl border border-white/6 rounded-xl',
    'glass-card': 'bg-[rgba(30,30,42,0.6)] backdrop-blur-sm border border-white/6 rounded-lg p-4',
    'glass-hover': 'hover:bg-white/4 transition-colors duration-150',

    // Text hierarchy
    'text-muted': 'text-neutral-400',
    'text-heading': 'text-neutral-100 font-semibold',
    'text-dim': 'text-neutral-500',

    // Badges — pill-shaped, subtle backgrounds
    'badge': 'px-2 py-0.5 rounded-full text-xs font-medium inline-flex items-center gap-1',
    'badge-green': 'badge bg-emerald-500/15 text-emerald-400 ring-1 ring-emerald-500/20',
    'badge-blue': 'badge bg-blue-500/15 text-blue-400 ring-1 ring-blue-500/20',
    'badge-red': 'badge bg-red-500/15 text-red-400 ring-1 ring-red-500/20',
    'badge-yellow': 'badge bg-amber-500/15 text-amber-400 ring-1 ring-amber-500/20',
    'badge-gray': 'badge bg-neutral-500/15 text-neutral-400 ring-1 ring-neutral-500/20',
    'badge-purple': 'badge bg-violet-500/15 text-violet-400 ring-1 ring-violet-500/20',

    // Buttons
    'btn-ghost': 'px-3 py-1.5 text-sm rounded-lg text-neutral-300 hover:bg-white/6 transition-colors duration-150',
    'btn-danger': 'px-3 py-1.5 text-sm rounded-lg bg-red-500/15 text-red-400 hover:bg-red-500/25 ring-1 ring-red-500/20 transition-colors duration-150',
    'btn-primary': 'px-3 py-1.5 text-sm rounded-lg bg-primary-500/15 text-primary-400 hover:bg-primary-500/25 ring-1 ring-primary-500/20 transition-colors duration-150',

    // Input fields
    'input-glass': 'w-full bg-white/4 border border-white/6 rounded-lg px-3 py-2 text-sm text-neutral-200 placeholder-neutral-500 outline-none focus:border-primary-500/40 focus:ring-1 focus:ring-primary-500/20 transition-all duration-150',

    // Data table
    'table-header': 'text-xs text-neutral-500 uppercase tracking-wider font-medium',
    'table-row': 'border-b border-white/4 hover:bg-white/3 transition-colors duration-100',
    'table-cell': 'px-4 py-2 tabular-nums',
  },
})
