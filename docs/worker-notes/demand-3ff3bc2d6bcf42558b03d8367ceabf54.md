Fixed the two govet shadow sites in go/dated.go (err = instead of err :=). gofmt, go vet and go test pass.
Left lp_solve_steps (PLR0913/PLR0917): fix needs a public signature change.
Left tools/check_c_exports.py S603: inline noqa is forbidden by check_lints.py and subprocess always triggers it.
check_lints.py: ok.
