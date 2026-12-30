# D205 — The browsers the tests start are muted
**2026-12-30 · decided (Kenny) · reverses Kenny's ruling of 2026-12-01 on issue 211, that the test browsers stay unmuted · built in the same pull request (D196)**

The page's checks run in headless Chromium and Firefox, and part of what they played came out of the
speakers of whoever ran the gate. Issue 211 proposed muting them, with a ⚠: check first that a muted
browser still runs the audio worklet at real time. Its comment of 2026-12-01 withdrew that,
unchecked: "The browsers are not muted. Item 3 is withdrawn, with its ⚠: the play test judges what the page
sounds."

What was found when it was checked: under `?auto` the page has always put its engine through a gain
of 0 (since 2026-11-23), and so have the listening page and `web/p4.html`. So `web/play.mjs`,
`web/listen.mjs` and `web/desktop.mjs` were silent already. What was heard was `web/hit.mjs` and
`web/install.mjs`, which open the page in Chromium as a person does.

Kenny, asked whether to reverse the ruling that the browsers are not muted, with yes recommended:
"I'm up for that. Let's try to do that reversing the browser ... muted".

1. **Chromium is started with `--mute-audio`,** in `web/browsers.mjs`, so every script that starts
   one has it. **Firefox's throwaway profile sets `media.volume_scale` to `"0.0"`,** in the three
   scripts that start one: `web/play.mjs`, `web/desktop.mjs` and `web/listen.mjs`. Today that is a
   second lock on pages that are silent already; it holds if a script ever opens the page as a person
   does.
2. **The mute is inside the browser, after the page.** The browser still opens its stream to the
   sound server, which still asks it for sound at the device's pace. So the audio clock the checks
   depend on is the same one. The machine's own volume, outputs and links are not touched.
3. **What the checks prove is unchanged.** They read the worklet's own trace, views, peaks and frame
   count, before the speakers; no check ever listened to the output. That a person hears the right
   sound was never proven here, and is not now.
4. **A sound device is still needed,** real or CI's null sink: Firefox runs no audio graph without
   one (`.github/workflows/test.yml`).
5. **`make hear` stays audible.** It starts no browser: a person opens the page in their own.

How it was shown (the numbers are in the pull request): the same phases, checks and snapshot before
and after in both browsers; the browsers' streams open and running while muted; what they carry,
recorded, all zeros with the mute and not without it, the page's gain set to 1 for that; and a
worklet stopped on purpose still failing the play test in both browsers with the mute on.

Not chosen: no sound device for the browsers, or a null sink on the machine that runs the gate (the
first stops Firefox's audio, the second changes that machine's sound for a test).
