import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [react()],
  // En développement, les appels /api partent vers la gateway.
  server: { proxy: { "/api": "http://localhost:3000" } },
});
