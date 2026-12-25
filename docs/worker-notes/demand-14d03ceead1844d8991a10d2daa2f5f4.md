Plan: fix Go sites, JS TS7006, Python ruff findings in listed files; behaviour unchanged.
Go sites done (tests pass); now python ruff fixes
Done: Go, Python, gens, JS JSDoc, ruff baseline shrunk to S603. Remaining: PLR0913/0917 on _factor/lp_solve_steps/trampoline (public/C signatures); gocritic bonds.go:42 left (false positive: w==1 would change behaviour).
