### Fixed

- `node beat/beat.mjs`, the command that checks and renders a beat file, no longer shows control
  characters from a beat's name or a file's: they are left out, as the terminal program leaves them
  out (D201; #347).
