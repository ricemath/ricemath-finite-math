Review gate scope against the five acceptance criteria.
Keep the merge gate unchanged; adjust review selection only where needed.
Extend existing focused self-tests before changing selection behavior.
Run focused Rust and scope checks; leave the whole gate to the factory.
Existing selector misses tests-only, neutral documentation, and language-owned support files; CodeGraph index is empty, so reading named files directly. Add failing self-test cases before ownership and selection changes.
