I inspected the symbol graph; the base already has src/number.rs and its public export.
The retained failure names docs/validation/ExactNumber.md as missing, so I will follow neighboring validation page conventions.
I will then run the specific validation_pages test and relevant lint checks.

Neighboring validation pages are spec-generated and strict tests check page title/sections, while public re-exports only require existence.
I will add the minimal ExactNumber page and run validation_pages plus lint.
Focused validation test now passes after adding pages for both root re-exports, ExactNumber and Fraction.
Rust formatting, clippy with warnings denied, and tools/lint/check_lints.py all completed without findings.
The full gate was not run due to the session's runtime constraint; the factory will run it on the resulting head.
