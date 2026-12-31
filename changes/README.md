# Changes not yet released

One file a pull request, named for its branch or its subject (`changes/step-off-is-heard.md`): the
lines a player would want to read, under the headings of [`CHANGELOG.md`](../CHANGELOG.md).

```
### Fixed

- On the page, one sentence in a player's words, wrapped at 100 characters with two spaces
  before each further line (D198; #345).
```

A Rack module not published yet keeps its lines in `rack/unpublished/<slug>.md`, in the same form, until
it is (D223).

The headings: Added, Changed, Deprecated, Removed, Fixed, Security. A line ends with its decision,
if it has one, and its pull request; outside work adds `, thanks @login` inside the brackets. The
pull request's number can be added once it is open. `make changelog` gathers the files into
`CHANGELOG.md` at a release (`docs/RELEASING.md`) and refuses a line without its number (D197).
