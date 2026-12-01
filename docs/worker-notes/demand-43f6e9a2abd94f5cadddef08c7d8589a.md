Ported src/matrix.rs and src/linsys.go order of operations to go/matrix.go and go/linsys.go.
Tests in go/matrix_test.go replay six functions for float64 and float32, plus edge cases.
Fixed: absT clash with solver.go, gofumpt spacing of T(x * y), gocyclo split.
tools/gate.sh ends with GATE GREEN.
