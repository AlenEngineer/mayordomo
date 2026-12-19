import adapter from "@sveltejs/adapter-static";
import { sveltekit } from "@sveltejs/kit/vite";
import { defineConfig } from "vite";

const api = process.env.API_URL ?? "http://127.0.0.1:3000";

export default defineConfig({
  plugins: [
    sveltekit({
      compilerOptions: {
        runes: ({ filename }) => (filename.split(/[/\\]/).includes("node_modules") ? undefined : true),
      },
      // One page for every path: the server sends web/dist/index.html for anything outside /api.
      adapter: adapter({ pages: "dist", fallback: "index.html" }),
    }),
  ],
  server: {
    port: Number(process.env.PORT ?? 5173),
    strictPort: true,
    proxy: {
      "/api": {
        target: api,
        configure: (proxy) =>
          proxy.on("proxyReq", (proxyReq, req) => {
            // The server names the sign-in callback after the host the browser used.
            if (req.headers.host) proxyReq.setHeader("x-forwarded-host", req.headers.host);
          }),
      },
    },
  },
});
