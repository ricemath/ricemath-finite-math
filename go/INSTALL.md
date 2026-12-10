# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler.

## Install

```text
go get ricemath.com/finite-math@latest
```

For a fixed version, use `go get ricemath.com/finite-math@v0.1.1`.

Import the package:

```go
import "ricemath.com/finite-math"
```

## Check

```go
package main

import (
	"fmt"

	finitemath "ricemath.com/finite-math"
)

func main() {
	fmt.Println(finitemath.Version)
}
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads it from 1.25.

## Offline builds

Run `go mod vendor` while you have network access. Then build with `-mod=vendor`.

## Work from a clone

```text
git clone https://github.com/ricemath/ricemath-finite-math
cd ricemath-finite-math/go
go test ./...
```

Some tests read files outside go/. They run only in a clone.

## Maintainers

The folder cgo holds an optional cgo package. It needs the build tag `ricemath_capi` and the static library of the Rust C API.
