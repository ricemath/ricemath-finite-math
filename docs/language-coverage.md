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

An empty table means that each language can have each function.

| language | function | reason |
| --- | --- | --- |
| matlab | finite_extra_payment_effect | It gives a record of several results; the single functions that it joins are in this language (docs/matlab.md). |
| matlab | finite_loan_compare | It gives a record of several results; the single functions that it joins are in this language (docs/matlab.md). |
| matlab | finite_loan_summary | It gives a record of several results; the single functions that it joins are in this language (docs/matlab.md). |
| matlab | finite_lp_solve_steps | It takes a callback for each tableau; the MEX gateway has no callback (docs/matlab.md). |
| matlab | finite_savings_goal | It gives a record of several results; the single functions that it joins are in this language (docs/matlab.md). |
