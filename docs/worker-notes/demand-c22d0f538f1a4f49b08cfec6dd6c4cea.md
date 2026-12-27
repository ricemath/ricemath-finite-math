I will inspect the CI workflow and existing C workflow checks, then wire platform jobs to run the complete C Rust test package.
I will add a regression check that enumerates capi/tests Rust files against workflow jobs and documented exceptions.
I will run focused C and workflow checks with a fresh target directory and record any local platform limitation.
The workflow now invokes package-wide C tests in native, musl, and emulated jobs; a single empty exception list is present.
I added a workflow regression test that rejects missing platform commands and verifies the prior command-less workflow fails.
Next I will format the Rust test, run it and the native C package command in a clean target folder, then inspect the diff.
