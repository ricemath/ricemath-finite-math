Inspect the repository rules and Excel wrapper for the eight requested C functions.
Use existing Excel names or documented technical exclusions where the wrapper cannot expose a function.
Update only task-owned coverage, Excel tests or documentation, and the generated Excel gap list.
Run focused checks; leave the full project gate to the factory as required by this run.
Confirmed five wasm methods can be exposed as spill ranges; C error introspection is handled by Excel exception translation. Preparing failing tests and wrappers.
Added five registered worksheet functions and three documented C error-helper exclusions. New tests failed before implementation and now pass, including generated simplex replay and invalid inputs.
