# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler.

## Add the module

```sh
go get ricemath.com/fluid-fittings@latest
```

To fix a version, use `@v<version>`, for example `@v0.1.1`.

Import the package:

```go
import "ricemath.com/fluid-fittings"
```

## Check

```go
package main

import (
	"fmt"

	fluidfittings "ricemath.com/fluid-fittings"
)

func main() {
	k, _ := fluidfittings.ChangeKBasis(0.0, 0.025, 0.05)
	fmt.Println(k, fluidfittings.Version)
}
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later.
The ricemath.com go-import page names the go/ folder of the repository. Go reads it from 1.25.

## Offline builds

Run `go mod vendor` once with network access. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-fluid-fittings
cd ricemath-fluid-fittings/go
go test ./...
```

The tests that need the repository files run only in a clone.

## For maintainers

The folder cgo holds an optional package that calls the Rust C library.
Build it with the build tag `ricemath_capi`.
