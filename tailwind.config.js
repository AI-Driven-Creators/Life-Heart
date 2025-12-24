/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{vue,js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        // 沉浸式模式專用色彩
        immersive: {
          bg: '#0a0a0a',
          glow: '#1a1a2e',
          accent: '#4a90a4',
        }
      },
      animation: {
        'breath-in': 'breathIn 4s ease-in-out',
        'breath-out': 'breathOut 6s ease-in-out',
        'pulse-soft': 'pulseSoft 4s ease-in-out infinite',
      },
      keyframes: {
        breathIn: {
          '0%': { transform: 'scale(0.8)', opacity: '0.4' },
          '100%': { transform: 'scale(1)', opacity: '0.8' },
        },
        breathOut: {
          '0%': { transform: 'scale(1)', opacity: '0.8' },
          '100%': { transform: 'scale(0.8)', opacity: '0.4' },
        },
        pulseSoft: {
          '0%, 100%': { opacity: '0.4', transform: 'scale(0.95)' },
          '50%': { opacity: '0.7', transform: 'scale(1)' },
        },
      },
    },
  },
  plugins: [],
}
