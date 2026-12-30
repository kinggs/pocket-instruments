### Changed

- In a terminal, `t`, `g`, `y` and `h` move a slider four times as far a press, a sixteenth of its travel,
  as on the page and in Rack. Where the terminal reports keys coming up, a held key moves it smoothly,
  end to end in a second, and that can be recorded. Shift with the key is the old fine step (D219; #321).

### Fixed

- In a terminal, the program no longer leaves the terminal in a broken state when it is ended by a signal
  (`kill`, or its window closed): it saves the beat and puts the terminal back, as it does when you quit (#321).
