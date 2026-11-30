# The reference patch

`make-showcase.mjs` writes `showcase.json`; `make -C rack showcase` checks it against `ported.json` and packs `rack/build/Showcase.vcv`.

When Kenny tunes the patch in Rack and saves it, port it in three steps:

1. `node rack/patch/diff-showcase.mjs <saved.vcv>` lists every module, param, cable and beat line the save changes, named.
2. Make those edits in `make-showcase.mjs` (marked with the date) and run it.
3. Write the save as the new `ported.json` (Kenny's `patch.json` less cable ids, plug orders, `leftModuleId`, `rightModuleId`, `gridOffset` and his sound card), list in its `notPorted` what is kept back and why, and run `make -C rack showcase`: it fails until the two agree.
