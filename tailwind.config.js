/** @type {import('tailwindcss').Config} */
export default {
  content: ['./src/**/*.{html,js,svelte,ts}'],
  darkMode: 'selector', // <--- THIS IS THE KEY FIX (used to be 'class')
  theme: {
    extend: {},
  },
  plugins: [],
}