import { resolve } from "node:path";
import { defineConfig } from "vite";
import tailwindcss from "@tailwindcss/vite";

const src = resolve(import.meta.dirname, "src");

export default defineConfig({
  root: src,
  base: "./",
  plugins: [tailwindcss()],
  clearScreen: false,
  build: {
    outDir: "../dist",
    emptyOutDir: true,
    target: "es2021",
    rollupOptions: {
      input: {
        overlay: resolve(src, "overlay.html"),
        settings: resolve(src, "settings.html"),
        recap: resolve(src, "recap.html"),
        phone: resolve(src, "phone.html"),
      },
    },
  },
  server: {
    host: "127.0.0.1",
    port: 1420,
    strictPort: true,
  },
});
