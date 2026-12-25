package dimensional

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func in(name string, v, s float64) Input[float64] {
	return Input[float64]{Name: name, M: Measured[float64]{v, s}, Range: Unbounded}
}

func TestPropagateCorrelatedVariance(t *testing.T) {
	g := []float64{2, -3}
	a, b := in("a", 1, 0.5), in("b", 1, 0.25)
	want := func(r float64) float64 {
		return math.Sqrt(4*0.25 + 9*0.0625 + 2*r*(2*-3*0.5*0.25))
	}
	id := [][]float64{{1, 0}, {0, 1}}
	for _, c := range []struct {
		m [][]float64
		r float64
	}{{nil, 0}, {id, 0}, {[][]float64{{1, 0.6}, {0.6, 1}}, 0.6}} {
		r := Propagate(5.0, []Input[float64]{a, b}, g, c.m)
		if r.Err != nil || math.Abs(r.StdDev-want(c.r)) > 1e-15 {
			t.Fatalf("r=%v got %v err %v want %v", c.r, r.StdDev, r.Err, want(c.r))
		}
	}
	r := Propagate(5.0, []Input[float64]{a, b}, g, [][]float64{{1, 2}, {2, 1}})
	var bc *BadCorrelationError
	if !errors.As(r.Err, &bc) {
		t.Fatalf("want BadCorrelationError, got %v", r.Err)
	}
}

func TestPropagateExactInputsAndUnits(t *testing.T) {
	// A temperature difference keeps its own units: its deviation is not rescaled.
	dt := Input[float64]{Name: "dt", M: Exact(10.0), Range: Unbounded}
	r := Propagate(1.0, []Input[float64]{dt, in("x", 3, 0.5)}, []float64{7, 4}, nil)
	if r.StdDev != 2 || len(r.Gradient) != 2 || r.Gradient[0] != 7 {
		t.Fatalf("got %+v", r)
	}
	r = Propagate(1.0, []Input[float64]{dt}, []float64{7}, nil)
	if r.StdDev != 0 || r.Err != nil {
		t.Fatalf("got %+v", r)
	}
	if m, err := NewMeasured(float32(1), 0.5); err != nil || m.StdDev != 0.5 {
		t.Fatal("units changed")
	}
}

func TestInvalidStdDev(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1.0, s)
		var e *BadStdDevError
		if !errors.As(err, &e) || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("s=%v err=%v", s, err)
		}
		r := Propagate(1.0, []Input[float64]{in("x", 1, s)}, []float64{1}, nil)
		if !errors.As(r.Err, &e) || e.Input != "x" || !strings.Contains(r.String(), "std_dev") {
			t.Fatalf("s=%v err=%v", s, r.Err)
		}
	}
}

func TestRangeBoundaries(t *testing.T) {
	rg := Range{Lo: 0, Hi: math.Inf(1), LoOpen: true}
	x := Input[float64]{Name: "v", M: Measured[float64]{1, 0.6}, Range: rg}
	r := Propagate(1.0, []Input[float64]{x}, []float64{1}, nil)
	if r.Err != nil || r.Warning == nil || r.Warning.Input != "v" || r.Warning.Kind != "near_limit" ||
		!strings.Contains(r.String(), "near_limit: v") {
		t.Fatalf("got %+v %s", r, r)
	}
	x.M = Measured[float64]{1, 0.4}
	if r = Propagate(1.0, []Input[float64]{x}, []float64{1}, nil); r.Warning != nil {
		t.Fatal("unexpected warning")
	}
	x.M = Measured[float64]{0, 0.1}
	r = Propagate(1.0, []Input[float64]{x}, []float64{1}, nil)
	if !errors.Is(r.Err, ErrInvalidInput) {
		t.Fatalf("got %v", r.Err)
	}
}
