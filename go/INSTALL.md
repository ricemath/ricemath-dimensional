# Install

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler.

## Install the module

```sh
go get ricemath.com/dimensional@latest
```

To use a fixed version, write `@v0.1.1`.

```sh
go get ricemath.com/dimensional@v0.1.1
```

Import the package:

```go
import "ricemath.com/dimensional"
```

## Check the install

```go
package main

import (
	"fmt"

	"ricemath.com/dimensional"
)

func main() {
	fmt.Println(dimensional.Version)
}
```

## Direct access

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` while you have network access. Then build with `go build -mod=vendor ./...`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-dimensional
cd ricemath-dimensional/go
go test ./...
```

The tests that need the repository run only in a clone.

## For maintainers

The folder cgo holds an optional package, `ricemath.com/dimensional/cgo`. It builds only with cgo and the build tag `ricemath_capi`. Build the Rust static library first. See [README.md](README.md).
