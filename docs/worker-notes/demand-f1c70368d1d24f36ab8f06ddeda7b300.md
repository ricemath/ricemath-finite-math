I will add the permanent public-function rustdoc section check and wire it into the project gate.
I will read the repository plan and lint conventions before implementing the stdlib-only checker.
I will verify missing-section failures, run the check against the crate, and run the full gate.
The task permits the lint script and gate changes; any missing API documentation will be completed in place.
The gate already checks rustdoc links with -D warnings; regression tests now exercise missing sections, Result returns, attributes, recursive source discovery, and ignored comments/strings. When::factor needs the three mandatory sections.
