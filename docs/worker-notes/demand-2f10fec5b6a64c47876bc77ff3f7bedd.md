I will fix the two reported gate-scope lint findings without changing scope selection.
I will inspect the existing scope tests and run the self-test and focused Rust tests.
The whole gate is excluded by this run budget; the factory runs it after handoff.
Reproduced both pyright and refurb findings. Replaced manual shell quoting with shlex.join and narrowed language names before sorting.
