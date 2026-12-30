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
//
// Muted (D205): the page's stream still opens and is asked for sound at the device's pace, so the
// audio clock is the one an unmuted run has; what reaches the speakers is silence. No check here
// listens to the output. Firefox's half is FIREFOX_MUTE, for its profile's user.js.
function chromiumArgs(args) {
  return [
    ...(process.getuid?.() === 0 ? ["--no-sandbox"] : []),
    "--mute-audio",
    ...(args.some((a) => a.startsWith("--window-size")) ? [] : ["--window-size=1280,1100"]),
    ...args,
  ];
}

// Firefox muted (D205), as --mute-audio does it above: a line for the profile's user.js.
export const FIREFOX_MUTE = 'user_pref("media.volume_scale", "0.0");\n';

export function launch(command, args, options = {}) {
  const child = spawn(command, command === "chromium" ? chromiumArgs(args) : args, {
    stdio: "ignore",
    ...options,
    detached: true,
  });
  children.push(child);
  return child;
}

// The page's Content Security Policy (D185 item 7): a check fails on anything a browser reports
// about it, the reports made while the HTML is parsed included. The harness reads each browser,
// so the page ships nothing for the test. What each browser was found to report, 2026-12-08
// (Chromium 158, Firefox 161; the build of D185, its pull request):
//   - Chromium's console (on stderr with CHROMIUM_CONSOLE) says a refused style attribute, a
//     refused load, and an error the page does not catch; but WebAssembly refused, where the page
//     catches the error, it says nothing. DevTools' issues (Audits.issueAdded, a
//     ContentSecurityPolicyIssue) carry every refusal, that one included. Both are read.
//   - Firefox's console reaches stdout only for console.log and the like
//     (devtools.console.stdout.content), never a refusal, so it is read through WebDriver BiDi's
//     log.entryAdded, which carries every refusal seen, a caught WebAssembly one included.
// Both browsers word a refusal, and a warning about the policy itself, with the policy's name.
const POLICY = /Content[- ]Security[- ]Policy/i;

// A browser's DevTools or BiDi socket, from the address it prints on stderr, and a call on it.
async function socket(child, name, address, url, onEvent) {
  let err = "",
    timer;
  const at = await new Promise((res, rej) => {
    const no = (why) =>
      rej(new Error(`${name} ${why}; it said:\n${err.trim().slice(-2000) || "(nothing)"}`));
    child.stderr.on("data", (d) => {
      if (err.length < 100000) err += d;
      const m = err.match(address);
      if (m) res(m[1]);
    });
    child.on("exit", () => no("stopped before it could be read"));
    timer = setTimeout(() => no("did not offer its DevTools within 30 seconds"), 30000);
  });
  clearTimeout(timer);
  const ws = new WebSocket(await url(at));
  await new Promise((r, j) => {
    ws.addEventListener("open", r);
    ws.addEventListener("error", () => j(new Error(`${name}'s socket at ${at} refused`)));
  });
  let id = 0;
  const pending = new Map();
  ws.addEventListener("message", (m) => {
    const d = JSON.parse(m.data);
    if (d.id && pending.has(d.id)) {
      pending.get(d.id)(d);
      pending.delete(d.id);
    } else onEvent(d);
  });
  ws.addEventListener("error", () => {});
  return (method, params = {}) =>
    new Promise((res, rej) => {
      pending.set(++id, (d) =>
        d.error ? rej(new Error(`${method}: ${JSON.stringify(d.error)}`)) : res(d.result),
      );
      ws.send(JSON.stringify({ id, method, params }));
    });
}

// Chromium's console: give it CHROMIUM_CONSOLE among its arguments and a piped stderr; the array
// returned fills as it runs. Messages from a browser extension (a machine's Chromium may come
// with one installed by policy) are not the page's; the address's query is dropped, so one
// refusal met on each of a page's reloads is listed once.
export const CHROMIUM_CONSOLE = ["--enable-logging=stderr", "--v=0"];
export function chromiumPolicy(child, found = []) {
  let rest = "";
  child.stderr.on("data", (d) => {
    const lines = (rest + d).split("\n");
    rest = lines.pop();
    for (const l of lines)
      if (/:CONSOLE[:(\]]/.test(l) && POLICY.test(l) && !/source: chrome-extension:/.test(l))
        found.push(
          `console: ${l.replace(/^\[[^\]]*\]\s*/, "").replace(/(source: [^?#\s]*)[?#]\S*/, "$1")}`,
        );
  });
  return found;
}

// DevTools' issues: a script that drives Chromium itself sends ISSUES once, before it navigates,
// and passes every event to chromiumIssue, which returns the refusal in words, or null.
export const ISSUES = "Audits.enable";
export function chromiumIssue(d) {
  const i = d.method === "Audits.issueAdded" && d.params?.issue;
  if (i?.code !== "ContentSecurityPolicyIssue") return null;
  const c = i.details?.contentSecurityPolicyIssueDetails || {};
  const s = c.sourceCodeLocation;
  return (
    `issue: ${c.violatedDirective} refused ${c.contentSecurityPolicyViolationType}` +
    (c.blockedURL ? ` ${c.blockedURL}` : "") +
    (s ? ` at ${s.url?.replace(/[?#].*/, "")} ${s.lineNumber + 1}` : "")
  );
}

// Both, for a Chromium started with CHROMIUM_CONSOLE, CHROMIUM_DEVTOOLS, a piped stderr and
// about:blank: navigate() goes to the page once the issues are being read.
export const CHROMIUM_DEVTOOLS = ["--remote-debugging-port=0"];
export async function chromiumPage(child) {
  const found = chromiumPolicy(child);
  const call = await socket(
    child,
    "chromium",
    /DevTools listening on (ws:\/\/\S+)/,
    async (at) =>
      (await (await fetch(`http://${new URL(at).host}/json/list`)).json()).find(
        (t) => t.type === "page",
      ).webSocketDebuggerUrl,
    (d) => {
      const i = chromiumIssue(d);
      if (i) found.push(i);
    },
  );
  await call(ISSUES);
  await call("Page.enable");
  return { found, navigate: (url) => call("Page.navigate", { url }) };
}

// Firefox, started with FIREFOX_CONSOLE among its arguments, a piped stderr and about:blank, its
// profile's user.js carrying FIREFOX_CONSOLE_PREFS (so the remote agent changes none of the
// browser's own preferences): navigate() goes to the page once the console is being read.
export const FIREFOX_CONSOLE = ["--remote-debugging-port=0"];
export const FIREFOX_CONSOLE_PREFS = 'user_pref("remote.prefs.recommended", false);\n';
export async function firefoxPolicy(child) {
  const found = [];
  const call = await socket(
    child,
    "firefox",
    /WebDriver BiDi listening on (ws:\/\/\S+)/,
    (at) => `${at}/session`,
    (d) => {
      if (d.method === "log.entryAdded" && POLICY.test(d.params?.text ?? ""))
        found.push(`console: ${d.params.text.replace(/\s+/g, " ").trim()}`);
    },
  );
  await call("session.new", { capabilities: {} });
  await call("session.subscribe", { events: ["log.entryAdded"] });
  const context = (await call("browsingContext.getTree")).contexts[0].context;
  return {
    found,
    navigate: (url) => call("browsingContext.navigate", { context, url, wait: "none" }),
  };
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
