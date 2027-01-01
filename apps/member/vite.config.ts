import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// base './' is required: Capacitor serves the bundle from the app assets.
export default defineConfig({
  plugins: [react()],
  base: './',
});
