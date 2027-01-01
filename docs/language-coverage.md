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
| csharp | finite_error_kind_name | the name is `ErrorKind.ToString()`: the name of an error kind is the name of the `ErrorKind` constant |
| csharp | finite_extra_payment_effect | the result is a record of eight values that joins single functions of this language (`Calc.Pmt`, `Calc.TotalInterest`, `Calc.Nper`); the package gives each value on its own |
| csharp | finite_loan_compare | the result is a record of seven values and the input is a pair of loan structs; the package gives each value on its own with `Calc.Pmt` and `Calc.TotalPaid` |
| csharp | finite_loan_summary | the result is a record of eight values that joins single functions of this language (`Calc.Pmt`, `Calc.TotalPaid`, `Calc.TotalInterest`, `Calc.Ipmt`, `Calc.Ppmt`); the package gives each value on its own |
| csharp | finite_savings_goal | the result is a record of five values that joins single functions of this language (`Calc.Pmt`, `Calc.Fv`); the package gives each value on its own |
| csharp | finite_status_name | a status code never goes back to the caller as a number: `FiniteMathException.Kind` is an `ErrorKind`, and its name is `ErrorKind.ToString()` |
| excel | finite_error_kind | C status codes are converted by the wasm wrapper to exceptions and by Excel to cell errors; cells do not receive the encoded C error code that this decoder takes. |
| excel | finite_error_kind_name | C error-kind names are carried in wasm exception messages and translated to Excel cell errors; the worksheet API does not return encoded C error codes to decode. |
| excel | finite_status_name | C return statuses are consumed by the wasm wrapper, which returns values or throws exceptions; Excel formulas receive a value or a cell error rather than a C return status. |
