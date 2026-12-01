// Every browser a page script starts is closed on every way out (issue 211): the end, a
// process.exit, a thrown error or a rejected promise, Ctrl+C (SIGINT), a caller's timeout
// (SIGTERM) and a closed terminal (SIGHUP). Found 2026-12-01: two headless Chromiums that
// web/install.mjs started outlived their script by forty minutes and played a drum loop on the
// speakers until a reboot, because only the script's happy path killed them.
//
//   import { profileDir, launch } from "./browsers.mjs";
//   const profile = profileDir("pi-hit-");         // a throwaway profile, removed on exit
//   const chrome = launch("chromium", [...args]);   // child_process.spawn, and tracked
//
// Each browser is started as the leader of its own process group, so a kill reaches its
// renderers and helpers too. The profiles go under $PI_PROFILES when it is set (make play sets
// it, and sweeps that folder when it is interrupted, for a script killed past any handler,
// SIGKILL included), else the system's temporary folder. The happy paths are unchanged: each
// script still stops its own browser and waits, as before.
//
// SPDX-License-Identifier: MIT
import { spawn } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const children = [];
const profiles = [];

export function profileDir(prefix) {
  const dir = mkdtempSync(join(process.env.PI_PROFILES || tmpdir(), prefix));
  profiles.push(dir);
  return dir;
}

export function launch(command, args, options = {}) {
  const child = spawn(command, args, { stdio: "ignore", ...options, detached: true });
  children.push(child);
  return child;
}

// Synchronous, so it can run in an "exit" handler.
function closeAll() {
  for (const c of children) {
    if (c.pid && c.exitCode === null && c.signalCode === null) {
      try {
        process.kill(-c.pid, "SIGKILL");
      } catch {
        try {
          c.kill("SIGKILL");
        } catch {}
      }
    }
  }
  for (const d of profiles)
    try {
      rmSync(d, { recursive: true, force: true });
    } catch {}
}

process.on("exit", closeAll);
for (const [signal, n] of [
  ["SIGINT", 2],
  ["SIGTERM", 15],
  ["SIGHUP", 1],
]) {
  process.on(signal, () => {
    console.log(`${process.argv[1]?.split("/").pop()}: ${signal}: closing the browsers it started`);
    closeAll();
    process.exit(128 + n);
  });
}
process.on("uncaughtException", (e) => {
  console.error(e);
  closeAll();
  process.exit(1);
});
process.on("unhandledRejection", (e) => {
  console.error(e);
  closeAll();
  process.exit(1);
});
