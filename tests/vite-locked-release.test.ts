import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const windowsTest = process.platform === "win32" ? test : test.skip;

windowsTest("Vite excluye un temporal de instalador bloqueado y sigue sirviendo el frontend", async () => {
  const root = resolve(import.meta.dir, "..");
  const fixture = await mkdtemp(resolve(import.meta.dir, ".vite-watcher-"));
  const lockedPath = resolve(fixture, "release", "installer.tmp");
  let locker: ReturnType<typeof Bun.spawn> | undefined;
  try {
    await mkdir(resolve(fixture, "release"));
    await mkdir(resolve(fixture, "src"));
    await writeFile(resolve(fixture, "src/main.tsx"), "export const served: boolean = true;");
    const script = `$stream = [IO.File]::Open('${lockedPath.replace(/'/g, "''")}', [IO.FileMode]::Create, [IO.FileAccess]::ReadWrite, [IO.FileShare]::None); try { [Console]::WriteLine('LOCKED'); [Threading.Thread]::Sleep(-1) } finally { $stream.Dispose() }`;
    const lockProcess = Bun.spawn(["powershell", "-NoProfile", "-EncodedCommand", Buffer.from(script, "utf16le").toString("base64")], { stdin: "ignore", stdout: "pipe", stderr: "pipe", windowsHide: true });
    locker = lockProcess;
    const reader = lockProcess.stdout.getReader();
    const { value } = await reader.read();
    expect(new TextDecoder().decode(value)).toContain("LOCKED");
    reader.releaseLock();
    // Usar Node, igual que el CLI de Vite/Tauri del entorno de desarrollo.
    const probe = Bun.spawn(["node", resolve(import.meta.dir, "fixtures/vite-watcher-probe.mjs"), fixture, lockedPath], { cwd: root, stdout: "pipe", stderr: "pipe", windowsHide: true });
    const [stdout, stderr, exitCode] = await Promise.all([new Response(probe.stdout).text(), new Response(probe.stderr).text(), probe.exited]);
    expect({ exitCode, stderr }).toEqual({ exitCode: 0, stderr: "" });
    expect(JSON.parse(stdout)).toEqual({ sourceServed: true, releaseWatched: false, errors: [] });
  } finally {
    if (locker) {
      locker.kill();
      await locker.exited;
    }
    await rm(fixture, { recursive: true, force: true });
  }
}, 30000);
