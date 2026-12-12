import { defineConfig } from 'vite';
import matiTheme from '../theme/vite.js';

// Relative base so the build works on GitHub Pages (served from /matimati/chinamitl/) and anywhere else.
export default defineConfig({
  base: './',
  build: { chunkSizeWarningLimit: 900 },
  // Palette of the day and light/dark, shared by every Mati Mati project.
  plugins: [matiTheme()],
});
