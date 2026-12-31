I inspected the symbol graph; the base already has src/number.rs and its public export.
The retained failure names docs/validation/ExactNumber.md as missing, so I will follow neighboring validation page conventions.
I will then run the specific validation_pages test and relevant lint checks.

Neighboring validation pages are spec-generated and strict tests check page title/sections, while public re-exports only require existence.
I will add the minimal ExactNumber page and run validation_pages plus lint.
