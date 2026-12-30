### Changed

- A beat file or a link whose name or credit holds an invisible control character is not opened, on
  any host, and Rhythm says where the character is. It refused most of these before; now it refuses
  the C1 ones too (U+0080 to U+009F). None of our own beats has one. To open such a file, take the
  character out of its text (D203; #350).
