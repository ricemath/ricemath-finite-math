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

The Fortran and R packages exclude the four whole-task functions below because of their
record results. Their READMEs document this package boundary; the component calculations
remain available. These rows record that boundary, not a restriction of either language.

| language | function | reason |
| --- | --- | --- |
| fortran | finite_extra_payment_effect | It gives a record of several results; the single functions that it joins are in this language (fortran/README.md). |
| fortran | finite_loan_compare | It gives a record of several results; the single functions that it joins are in this language (fortran/README.md). |
| fortran | finite_loan_summary | It gives a record of several results; the single functions that it joins are in this language (fortran/README.md). |
| fortran | finite_savings_goal | It gives a record of several results; the single functions that it joins are in this language (fortran/README.md). |
| r | finite_extra_payment_effect | It gives a record of several results; the single functions that it joins are in this language (r/README.md; r/tests/testthat/test-bonds.R). |
| r | finite_loan_compare | It gives a record of several results; the single functions that it joins are in this language (r/README.md; r/tests/testthat/test-bonds.R). |
| r | finite_loan_summary | It gives a record of several results; the single functions that it joins are in this language (r/README.md; r/tests/testthat/test-bonds.R). |
| r | finite_savings_goal | It gives a record of several results; the single functions that it joins are in this language (r/README.md; r/tests/testthat/test-bonds.R). |
