step "Lint of the languages other than Rust and Python (tools/lint.sh --all)"
sh tools/lint.sh --all
step "Lint script: temporary repository test"
sh tests/lint/lint_script_test.sh
