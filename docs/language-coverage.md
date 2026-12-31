# Language coverage

Each language package has the same functions as the C library. Some functions are not in every
language yet. Each language has its own list at `tools/language_gaps/LANGUAGE.txt`; a language
with no gaps has no file. When a function cannot be in a language, the table below names the
language, the function and the reason. A function that is in a language under another name is not a gap.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.

The table records alternate names and technical exclusions.

| language | function | reason |
| --- | --- | --- |
| ada | finite_lp_solve | the name is Simplex.Solve, using Simplex.From_Float for inputs and Simplex.To_Float for outputs |
| ada | finite_lp_solve_exact | the name is Simplex.Solve |
| ada | finite_lp_solve_steps | the name is Simplex.Solve with On_Step |
