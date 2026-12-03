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

// For rmSync on a profile: a browser just killed can still be writing into it, and the removal
// then fails with ENOTEMPTY (seen in web/install.mjs with four scripts at once, 2026-12-02). Node
// tries again on that error when told how often.
export const RETRY = { maxRetries: 10, retryDelay: 100 };

export function profileDir(prefix) {
  const dir = mkdtempSync(join(process.env.PI_PROFILES || tmpdir(), prefix));
  profiles.push(dir);
  return dir;
}

// What every Chromium these scripts start is given, whatever the script asks for.
//
// As root, no sandbox: Chromium refuses to start as root with its sandbox on, and a container or
// a cloud session runs as root, so the page never loaded there and every check timed out. The
// pages these scripts open are our own, served from this checkout. Any other user keeps it.
//
// A window size, unless the script names one: headless Chromium's own default is not one size.
// Chrome for Testing 158 opened 780 by 380 inside, which the page reads as a phone on its side
// too small to play (D158), so it drew no instrument and four phases of web/play.mjs failed on
// what was not there (found 2026-12-02).
function chromiumArgs(args) {
  return [
    ...(process.getuid?.() === 0 ? ["--no-sandbox"] : []),
    ...(args.some((a) => a.startsWith("--window-size")) ? [] : ["--window-size=1280,1100"]),
    ...args,
  ];
}

export function launch(command, args, options = {}) {
  const child = spawn(command, command === "chromium" ? chromiumArgs(args) : args, {
    stdio: "ignore",
    ...options,
    detached: true,
  });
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
      rmSync(d, { recursive: true, force: true, ...RETRY });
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
