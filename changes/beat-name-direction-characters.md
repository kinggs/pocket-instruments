### Changed

- A beat file or a link whose name or credit holds an invisible character that changes a line's
  direction (U+202A to U+202E, U+2066 to U+2069) is not opened, on any host, and Rhythm says where
  the character is: one could make a name read backwards. None of our own beats has one. To open such
  a file, take the character out of its text (D209; #352).
