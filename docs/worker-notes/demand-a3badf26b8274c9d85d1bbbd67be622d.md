Implement the C99 header and smoke program against the existing Rust C ABI.
Read repository rules and all C exports; preserve existing implementations and gate steps.
Exercise every export, layout, exact examples, and error records; add offline gate checks.
Verify the deliberate int64_t layout failure, restore the header, and run the full gate.
