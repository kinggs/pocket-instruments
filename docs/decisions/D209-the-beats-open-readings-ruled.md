# D209 — The beat's open readings are ruled: the agent's command's eight and the link's two stand as built, and a beat's name and credit hold no direction-changing characters, still beat 1
**2026-12-30 · items 1 to 3 and 5 decided (Kenny); item 4 the coordinating session's recommendation, which Kenny delegated: merging the pull request that adds this file rules it · amends `docs/BEAT.md`, "Built", reading 5, as D203 did, and rules what D203 left · built in the same pull request (D196)**

1. **The eight readings of the agent's command are accepted as built** (`docs/BEAT.md`, "Built
   (issue 163)"). Kenny: "your eight readings, I agree with all of them and with your default rulings on
   them, so happy with all of those."
2. **"Your last beat" holds one beat, as built** (`docs/LINK.md`, "Opening a link never replaces work
   silently"). Kenny: "for the last beat, I think let's create an issue that actually holds history of
   beats. It might be a nice thing to do." That is issue 355, not designed here.
3. **A link carries the address of the page it was made on, as built,** so one made on a pull request's
   preview opens there and ends with it. Kenny: "I understand number two, that's okay. Few people should
   work through the pull requests preview, so I think we'll have to be all right with that."
4. **`name` and `credit` refuse the characters that embed, override or isolate a line's direction:**
   U+202A to U+202E and U+2066 to U+2069. One of them can make a name read backwards, or reorder the
   words a host prints after it. Kenny: "I have no idea about the direction changing characters, just go
   with whatever we want to do on those. If it's just simple to fix, we should do it now as part of
   something small that we're busy doing already."
   - **As D203 has it for C1:** the reader refuses with the same message, at the first such character's
     column (`line 2, column 7: name takes printable text: no tabs or control characters`); the writer
     refuses a snapshot that holds one (`PIB_ERR_SNAPSHOT`), changed in the same commit; a link is held
     to the same.
   - **Still beat 1,** for D203's reason: such a file was never meant to be one.
   - **Not refused:** the direction marks U+200E, U+200F and U+061C. They override nothing, and a name
     written right to left can need them (O209, answered below).

5. **Proof P9's result is worded as Kenny approved it on 2026-12-30** (`docs/PROOFS.md`): closed, not
   passed. No written yes was given and no objection was raised (R149, D174).

What it leaves, as D203 does: a beat kept as a snapshot with such a character in its name still loads
and plays, but cannot be saved as a file or a link. What a host prints is not changed here: the terminal
program's `printable` and the agent's command's `say` drop control characters and not yet these (O209,
answered below).

Not chosen: showing the characters as they are (a shared beat's name could mislead whoever opens it);
refusing the direction marks too; each host dropping them (D203 says why not).

## Open

| ID | Question | Needs |
|---|---|---|
| O209 | (1) Should what the terminal program and the agent's command print also drop the direction characters of item 4, which a snapshot's name or a file's path can still hold? (2) Should the direction marks U+200E, U+200F and U+061C stay allowed in a name? | Kenny. Recommended: (1) yes, when either filter is next touched; (2) yes |

## Answers

- O209: both as recommended (Kenny, 2026-12-30). (1) Yes: each filter gains the characters of item 4
  when it is next touched. (2) Yes: the three direction marks stay allowed.
