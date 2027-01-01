I will fix the two reported gate-scope lint findings without changing scope selection.
I will inspect the existing scope tests and run the self-test and focused Rust tests.
The whole gate is excluded by this run budget; the factory runs it after handoff.
Reproduced both pyright and refurb findings. Replaced manual shell quoting with shlex.join and narrowed language names before sorting.
Focused scope self-test and Rust wrapper passed (1 test, 9.78 seconds). Pyright and refurb now pass; checking configured Python lint.
Complete: both reported findings are fixed. Scope self-test, Rust wrapper, pyright, refurb, repository Python lint step, configured formatting, and diff whitespace checks pass. Whole gate remains for the factory as required.
