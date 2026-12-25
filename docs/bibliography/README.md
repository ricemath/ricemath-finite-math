# Sources and methods of the public functions

Every public function shows where its method comes from and how it works inside. `tools/bibliography.py`
(`--check` in `tools/gate.sh`) keeps the register true. A gap stays visible until it is closed.

Files (the same form in every ricemath library):

- `works.toml`: one table for each work, `[brent1973]` (first author and year): `kind` (paper, book, standard,
  report, dataset, web, code), `authors`, `title`, `year`, and when they exist `container`, `volume`, `issue`,
  `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the data were checked and the date, or "no".
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the
  plain accessors of a type. Keys: `kind`, `method` = `docs/methods/<module>.md#<heading>`, `refs` = a list of
  `{work, locator, read, via, role}`, `note`. `read` is `direct`, `via` (then `via` is the key of the work that was
  read) or `none`. `role` is formula, algorithm, constants, range or see-also. `kind` is published, textbook,
  derived, definition, algorithm, constants or same-as (`of` = the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation,
  the steps that the code does, the range and errors, and the derivation or the source. The heading is the name of
  the function; the anchor is the lower-case heading with `-` for each run of other characters.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt` (here): the names at the start; it only gets shorter.

A function is complete when it is: `definition` or `derived`, with a paragraph that starts `Definition:` or
`Derivation:` in its section (the derivation goes from stated starting equations); or another kind with one ref
that has a locator and `read` direct or via; or same-as a complete function. Fitted coefficients cannot be
derived. A work that nobody read has `read: none` and `locator: "missing"`; its function stays in the gap list
unless a full derivation makes it `derived` (then the work is see-also).

`python3 -I tools/bibliography.py --write` makes `works.bib`, `docs/pages/bibliography.md`, the `# References`
part of each rustdoc, a Sources line for each function in `docs/pages/functions.md` and one line in `README.md`.
`--check` fails, with the name and what to write, when an entry or a section is missing, a complete function is in
the gap list, a gap is not in `first-gaps.txt`, a name is not in `src/`, a ref names no work, `via` or a heading is
missing, a direct or via ref has no locator, or a written file differs from what `--write` gives. A spec citation
with `work: <key>` may not say more than the register.

Rule of 2026-12-25: only public papers, government publications and open works whose licence fits MIT OR
Apache-2.0 are sources; a paid standard is not (see `AGENTS.md`).
