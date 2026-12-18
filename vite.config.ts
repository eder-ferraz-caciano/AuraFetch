/// <reference types="vitest/config" />
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// #region Configuração do Vite
// No build do Tauri os assets ficam na raiz; no GitHub Pages, em /AuraFetch/.
const isTauri = !!process.env.TAURI_ENV_PLATFORM;

export default defineConfig({
    base: isTauri ? '/' : '/AuraFetch/',
    plugins: [react()],
    build: {
        chunkSizeWarningLimit: 900,
    },
    test: {
        environment: 'jsdom',
        include: ['src/**/*.test.ts'],
    },
});
// #endregion
