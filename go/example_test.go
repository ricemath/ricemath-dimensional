package dimensional_test

import (
	"errors"
	"fmt"

	dimensional "github.com/ricemath/ricemath-dimensional-rust/go"
)

func ExampleCatalog() {
	// docs:start
	number := dimensional.Catalog()[0]
	fmt.Printf("%s: %s; %s; %s\n", number.Symbol, number.Name, number.Function, number.Definition)
	// docs:end

	// Output:
	// Re: Reynolds number; reynolds; rho v l / mu
}

func ExampleReynolds() {
	// Test numbers from the first successful Reynolds fixture row, in coherent SI units.
	value, err := dimensional.Reynolds(998.2, 1.5, 0.05, 0.001002)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Re: %.10g\n", value)
	// Output:
	// Re: 74715.56886
}

func ExamplePrandtl() {
	// Test numbers from the first successful Prandtl fixture row, in coherent SI units.
	value, err := dimensional.Prandtl(4182.0, 0.001002, 0.598)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Pr: %.10g\n", value)
	// Output:
	// Pr: 7.007297659
}

func ExampleRank() {
	// Dimensions from the first successful rank row of exact.tsv.
	variables := []dimensional.Dimension{
		dimensional.NewDimension(1, -1, -2, 0, 0, 0, 0),
		dimensional.NewDimension(0, 1, 0, 0, 0, 0, 0),
		dimensional.NewDimension(0, 1, 0, 0, 0, 0, 0),
		dimensional.NewDimension(1, -3, 0, 0, 0, 0, 0),
		dimensional.NewDimension(1, -1, -1, 0, 0, 0, 0),
		dimensional.NewDimension(0, 1, -1, 0, 0, 0, 0),
		dimensional.NewDimension(0, 1, 0, 0, 0, 0, 0),
	}
	value, err := dimensional.Rank(variables)
	if err != nil {
		panic(err)
	}
	fmt.Printf("rank: %d\n", value)
	// Output:
	// rank: 3
}

func Example_errors() {
	// docs:start
	// Test numbers from the first Reynolds NoValue row; all inputs are valid.
	_, err := dimensional.Reynolds(1.0695798916933321e+304, 1.607262910779401e+301, 0.05, 0.001002)
	fmt.Printf("no value: %t\n", errors.Is(err, dimensional.ErrNoValue))
	var detail *dimensional.NoValueError
	if errors.As(err, &detail) {
		fmt.Printf("reason: %s\n", detail.Reason)
	}
	// docs:end

	// Output:
	// no value: true
	// reason: the result is not a finite value of the type
}
