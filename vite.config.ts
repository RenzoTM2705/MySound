import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

// Una página por ventana: cada ventana carga solo su propio código.
export default defineConfig({
  plugins: [react(), tailwindcss()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**", "**/spikes/**"] },
  },
  build: {
    target: "es2022",
    rollupOptions: {
      input: { island: "island.html", settings: "settings.html" },
    },
  },
  test: {
    include: ["src/**/*.test.ts"],
  },
});
