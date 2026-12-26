# Changes

## 0.1.0, unreleased

The first version, for the draft 0.1 of the protocol.

### Since it became public

2026-12-26, after the four client libraries had been compared with each other:

- An engine has ended when its process has ended, also if a program that it started still holds its
  pipes. Before, its calls stayed open as long as that program lived.
- A time limit on the handshake fails the call at once. So does every other failure there; the engine
  still gets its two seconds, but nobody waits for them.
- Fields that mean nothing where they stand no longer end the session: the `status` of another kind of
  error, or a `winner` while the game goes on. `-0` is read as an integer.
- Progress that waits is also limited to 16 MiB for each search.
- A panic in the program's writer for the standard error no longer stops the reading.
- Batch files are refused on Windows.
- Results, errors and the enums of the protocol are `#[non_exhaustive]`, so that later versions can
  add to them. The types have explanations.
- No longer public, since nobody needs them: `ConversionError`, `Id`, the field `search` of
  `ProgressParams`, and the params and results that the methods of `Session` and `Search` stand for.
