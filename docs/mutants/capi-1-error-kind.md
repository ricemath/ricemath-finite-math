Not caught before this row: 1; killed by this row: 1 (verified with cargo-mutants 27.1.0); listed as equivalent: 0.

| Location | Mutation | Result |
|---|---|---|
| capi/src/lib.rs `rm_finite_error_kind` | replace body with `1` | Killed by `kind_is_low_byte_of_code` (code 0 gives 0, code 256 gives 0). |

## Timeout

`copy_text`, `delete !` in `while !text.is_char_boundary(end)`: with the `!` removed the loop runs while `end` is on a boundary, and `end.saturating_sub(1)` stops at 0, which is always a boundary. For any ASCII text the loop never ends. No limit stops it. The code is not changed in this row; location: capi/src/lib.rs line 147.

Validation: both runs of the requested cargo-mutants command tested 78 mutants each: 68 caught, 9 unviable, 1 timeout, and none missed. The timeout is the `copy_text` mutation described above.
