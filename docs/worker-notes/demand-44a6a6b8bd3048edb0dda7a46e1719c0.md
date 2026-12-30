Plan: pin libm to =0.2.16 in every Cargo.toml that names it; fix tests/libm_pin.rs so it reads Cargo.toml and asserts the pin. Then run the focused tests.
unpacked check run
appended libm manifest pin test to plain_api_unchanged.rs
