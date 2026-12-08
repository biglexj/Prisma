import { once } from "node:events";
import { createServer as createHttpServer } from "node:http";
import { resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { createServer } from "vite";

const projectRoot = resolve(import.meta.dirname, "../..");
const [, , root, lockedPath] = process.argv;
const host = "127.0.0.1";
const server = await createServer({
  root,
  configFile: resolve(projectRoot, "vite.config.ts"),
  cacheDir: resolve(root, "node_modules/.vite"),
  logLevel: "silent",
  optimizeDeps: { noDiscovery: true, include: [] },
  server: { middlewareMode: true, hmr: false },
});
const http = createHttpServer(server.middlewares);
try {
  const errors = [];
  server.watcher.on("error", error => errors.push(error.message));
  const listening = once(http, "listening");
  http.listen(0, host);
  await listening;
  const sourceDir = resolve(root, "src").replaceAll("\\", "/");
  const watchDeadline = AbortSignal.timeout(15_000);
  while (!Object.entries(server.watcher.getWatched()).some(([directory, files]) =>
    directory.replaceAll("\\", "/") === sourceDir && files.includes("main.tsx")
  )) {
    await delay(50, undefined, { signal: watchDeadline });
  }
  // Pedir explícitamente la vigilancia reproduce la detección de un instalador bloqueado.
  server.watcher.add(lockedPath);
  await delay(350);
  const source = await fetch(`http://${host}:${http.address().port}/src/main.tsx`, {
    signal: AbortSignal.timeout(10_000),
  });
  const watched = Object.keys(server.watcher.getWatched()).map(path => path.replaceAll("\\", "/"));
  console.log(JSON.stringify({
    sourceServed: source.ok,
    releaseWatched: watched.includes(resolve(root, "release").replaceAll("\\", "/")),
    errors,
  }));
} finally {
  const closing = new Promise(done => http.close(done));
  http.closeAllConnections();
  await Promise.all([closing, server.close()]);
}
