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

The table records alternate names, technical differences of each language API and technical exclusions.

The Fortran and R packages exclude the four whole-task functions below because of their
record results. Their READMEs document this package boundary; the component calculations
remain available. These rows record that boundary, not a restriction of either language.

| language | function | reason |
| --- | --- | --- |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
| ada | finite_lp_solve | the name is Simplex.Solve, using Simplex.From_Float for inputs and Simplex.To_Float for outputs |
| ada | finite_lp_solve_exact | the name is Simplex.Solve |
| ada | finite_lp_solve_steps | the name is Simplex.Solve with On_Step |
| csharp | finite_error_kind_name | the name is `ErrorKind.ToString()`: the name of an error kind is the name of the `ErrorKind` constant |
| csharp | finite_extra_payment_effect | the result is a record of eight values that joins single functions of this language (`Calc.Pmt`, `Calc.TotalInterest`, `Calc.Nper`); the package gives each value on its own |
| csharp | finite_loan_compare | the result is a record of seven values and the input is a pair of loan structs; the package gives each value on its own with `Calc.Pmt` and `Calc.TotalPaid` |
| csharp | finite_loan_summary | the result is a record of eight values that joins single functions of this language (`Calc.Pmt`, `Calc.TotalPaid`, `Calc.TotalInterest`, `Calc.Ipmt`, `Calc.Ppmt`); the package gives each value on its own |
| csharp | finite_savings_goal | the result is a record of five values that joins single functions of this language (`Calc.Pmt`, `Calc.Fv`); the package gives each value on its own |
| csharp | finite_status_name | a status code never goes back to the caller as a number: `FiniteMathException.Kind` is an `ErrorKind`, and its name is `ErrorKind.ToString()` |
| excel | finite_error_kind | C status codes are converted by the wasm wrapper to exceptions and by Excel to cell errors; cells do not receive the encoded C error code that this decoder takes. |
| excel | finite_error_kind_name | C error-kind names are carried in wasm exception messages and translated to Excel cell errors; the worksheet API does not return encoded C error codes to decode. |
| excel | finite_status_name | C return statuses are consumed by the wasm wrapper, which returns values or throws exceptions; Excel formulas receive a value or a cell error rather than a C return status. |
| excel-xll | finite_error_kind_name | a worksheet cell gets an Excel error value (#NUM! or #VALUE!), never a C error code, so no code reaches a cell to turn into text |
| excel-xll | finite_extra_payment_effect | the result is a record of several values that one cell cannot hold; the single functions that it joins are in the add-in |
| excel-xll | finite_irr_dated | Excel has IRR and XIRR itself; the add-in does not copy a dated cash flow function |
| excel-xll | finite_loan_compare | the result is a record of several values that one cell cannot hold; the single functions that it joins are in the add-in |
| excel-xll | finite_loan_summary | the result is a record of several values that one cell cannot hold; the single functions that it joins are in the add-in |
| excel-xll | finite_lp_solve_steps | the function takes a callback, and a worksheet function cannot give a callback |
| excel-xll | finite_npv_dated | Excel has NPV and XNPV itself; the add-in does not copy a dated cash flow function |
| excel-xll | finite_savings_goal | the result is a record of several values that one cell cannot hold; the single functions that it joins are in the add-in |
| excel-xll | finite_status_name | the LP status is the number 0, 1 or 2 in the first cell of the result column, and no function of the add-in returns a status code to name |
| excel-xll | finite_version | the version of the add-in is a property of the XLL file, and a worksheet function would repeat it |
| excel-xll | finite_xirr | Excel has XIRR itself; the add-in does not copy it |
| excel-xll | finite_xirr_all | Excel has XIRR itself; the add-in does not copy it, and a root list is a record of unknown length |
| excel-xll | finite_xirr_u | Excel has XIRR itself; the add-in does not copy it |
| excel-xll | finite_xnpv | Excel has XNPV itself; the add-in does not copy it |
| excel-xll | finite_xnpv_u | Excel has XNPV itself; the add-in does not copy it |
| excel-xll | finite_xnpv_with | Excel has XNPV itself; the add-in does not copy it |
| fortran | finite_extra_payment_effect | It gives a record of several results; the single functions that it joins are in this language (fortran/README.md). |
| fortran | finite_loan_compare | It gives a record of several results; the single functions that it joins are in this language (fortran/README.md). |
| fortran | finite_loan_summary | It gives a record of several results; the single functions that it joins are in this language (fortran/README.md). |
| fortran | finite_savings_goal | It gives a record of several results; the single functions that it joins are in this language (fortran/README.md). |
| matlab | finite_extra_payment_effect | It gives a record of several results; the single functions that it joins are in this language (docs/matlab.md). |
| matlab | finite_loan_compare | It gives a record of several results; the single functions that it joins are in this language (docs/matlab.md). |
| matlab | finite_loan_summary | It gives a record of several results; the single functions that it joins are in this language (docs/matlab.md). |
| matlab | finite_lp_solve_steps | It takes a callback for each tableau; the MEX gateway has no callback (docs/matlab.md). |
| matlab | finite_savings_goal | It gives a record of several results; the single functions that it joins are in this language (docs/matlab.md). |
| perl | finite_error_kind | Pure Perl calls return values or throw typed exception objects; there are no packed C error codes or numeric ABI statuses to decode. |
| perl | finite_error_kind_name | Pure Perl calls return values or throw typed exception objects; there are no packed C error codes or numeric ABI statuses to decode. |
| perl | finite_extra_payment_effect | It gives a record of several results; the single functions that it joins are in this language. |
| perl | finite_loan_compare | It gives a record of several results; the single functions that it joins are in this language. |
| perl | finite_loan_summary | It gives a record of several results; the single functions that it joins are in this language. |
| perl | finite_lp_solve | the float form is not offered; lp_solve_exact takes decimal text and gives exact Math::BigRat fractions, which has no rounding |
| perl | finite_savings_goal | It gives a record of several results; the single functions that it joins are in this language. |
| perl | finite_status_name | Pure Perl calls return values or throw typed exception objects; there are no packed C error codes or numeric ABI statuses to decode. |
| r | finite_extra_payment_effect | It gives a record of several results; the single functions that it joins are in this language (r/README.md; r/tests/testthat/test-bonds.R). |
| r | finite_loan_compare | It gives a record of several results; the single functions that it joins are in this language (r/README.md; r/tests/testthat/test-bonds.R). |
| r | finite_loan_summary | It gives a record of several results; the single functions that it joins are in this language (r/README.md; r/tests/testthat/test-bonds.R). |
| r | finite_savings_goal | It gives a record of several results; the single functions that it joins are in this language (r/README.md; r/tests/testthat/test-bonds.R). |
