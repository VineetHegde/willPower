import { defineConfig } from 'vite';
import { sveltekit } from '@sveltejs/kit/vite';
import tailwindcss from '@tailwindcss/vite';

export default defineConfig({
  plugins: [
    tailwindcss(),
    sveltekit()
  ],
  // ADD THIS BLOCK TO FIX THE PORT MISMATCH
  server: {
    port: 1420,
    strictPort: true,
  }
});