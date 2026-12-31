Inspect the repository rules and Excel wrapper for the eight requested C functions.
Use existing Excel names or documented technical exclusions where the wrapper cannot expose a function.
Update only task-owned coverage, Excel tests or documentation, and the generated Excel gap list.
Run focused checks; leave the full project gate to the factory as required by this run.
Confirmed five wasm methods can be exposed as spill ranges; C error introspection is handled by Excel exception translation. Preparing failing tests and wrappers.
Added five registered worksheet functions and three documented C error-helper exclusions. New tests failed before implementation and now pass, including generated simplex replay and invalid inputs.
Financial fixture replay and generated simplex replay pass (seven tests, under one second total). Updated metadata, registration count and language docs; running all Excel gate steps and existing Excel tests next.
Coverage checker confirms exactly eight Excel gaps removed and no additions. Type checking found a test Map inference issue; added an explicit type and reran the focused Excel suite and lint steps.
All 68 Excel tests pass after metadata and documentation updates; add-in build and page-check self-test pass. Resolving TypeScript inference in fixture replay without adding a lint exception.
Completed: five worksheet functions, three technical coverage exclusions, generated metadata and eight gap removals. All 68 Excel tests, strict TypeScript, ESLint, formatting, metadata, manifest, add-in build and page checks pass; full gate remains for the factory under the run instructions.
