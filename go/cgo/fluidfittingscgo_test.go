//go:build cgo && ricemath_capi

package fluidfittingscgo

import (
	"errors"
	"math"
	"os"
	"reflect"
	"strings"
	"sync"
	"testing"

	pure "ricemath.com/fluid-fittings"
	"ricemath.com/fluid-fittings/internal/fixture"
)

// withdrawnWhole lists the functions that docs/withdrawn.txt names whole (no `[meters]` part).
func withdrawnWhole(t testing.TB) map[string]bool {
	t.Helper()
	data, err := os.ReadFile("../../docs/withdrawn.txt")
	if err != nil {
		t.Fatal(err)
	}
	names := map[string]bool{}
	for _, line := range strings.Split(string(data), "\n") {
		name, _, _ := strings.Cut(line, "\t")
		if name != "" && !strings.Contains(name, "[") {
			names[name] = true
		}
	}
	return names
}

type functionPair struct {
	name                 string
	go64, c64, go32, c32 any
}

func functions() []functionPair {
	return []functionPair{
		{"cv_to_kv", pure.CvToKv[float64], CvToKv, pure.CvToKv[float32], CvToKvF32},
		{"kv_to_cv", pure.KvToCv[float64], KvToCv, pure.KvToCv[float32], KvToCvF32},
		{"k_to_kv", pure.KToKv[float64], KToKv, pure.KToKv[float32], KToKvF32},
		{"kv_to_k", pure.KvToK[float64], KvToK, pure.KvToK[float32], KvToKF32},
		{"k_to_cv", pure.KToCv[float64], KToCv, pure.KToCv[float32], KToCvF32},
		{"cv_to_k", pure.CvToK[float64], CvToK, pure.CvToK[float32], CvToKF32},
		{"change_k_basis", pure.ChangeKBasis[float64], ChangeKBasis, pure.ChangeKBasis[float32], ChangeKBasisF32},
		{"pressure_drop", pure.PressureDrop[float64], PressureDrop, pure.PressureDrop[float32], PressureDropF32},
		{"k_from_pressure_drop", pure.KFromPressureDrop[float64], KFromPressureDrop, pure.KFromPressureDrop[float32], KFromPressureDropF32},
		{"expansion_sudden", pure.ExpansionSudden[float64], ExpansionSudden, pure.ExpansionSudden[float32], ExpansionSuddenF32},
		{"entrance_sharp", pure.EntranceSharp[float64], EntranceSharp, pure.EntranceSharp[float32], EntranceSharpF32},
		{"exit_normal", pure.ExitNormal[float64], ExitNormal, pure.ExitNormal[float32], ExitNormalF32},
		{"entrance_rounded", pure.EntranceRounded[float64], EntranceRounded, pure.EntranceRounded[float32], EntranceRoundedF32},
		{"entrance_angled", pure.EntranceAngled[float64], EntranceAngled, pure.EntranceAngled[float32], EntranceAngledF32},
		{"entrance_beveled", pure.EntranceBeveled[float64], EntranceBeveled, pure.EntranceBeveled[float32], EntranceBeveledF32},
		{"entrance_distance", pure.EntranceDistance[float64], EntranceDistance, pure.EntranceDistance[float32], EntranceDistanceF32},
		{"contraction_sudden", pure.ContractionSudden[float64], ContractionSudden, pure.ContractionSudden[float32], ContractionSuddenF32},
		{"contraction_rounded", pure.ContractionRounded[float64], ContractionRounded, pure.ContractionRounded[float32], ContractionRoundedF32},
		{"contraction_conical", pure.ContractionConical[float64], ContractionConical, pure.ContractionConical[float32], ContractionConicalF32},
		{"diffuser_conical", pure.DiffuserConical[float64], DiffuserConical, pure.DiffuserConical[float32], DiffuserConicalF32},
		{"bend_rounded", pure.BendRounded[float64], BendRounded, pure.BendRounded[float32], BendRoundedF32},
		{"bend_miter", pure.BendMiter[float64], BendMiter, pure.BendMiter[float32], BendMiterF32},
		{"orifice_expansibility", pure.OrificeExpansibility[float64], OrificeExpansibility, pure.OrificeExpansibility[float32], OrificeExpansibilityF32},
		{"orifice_pressure_loss", pure.OrificePressureLoss[float64], OrificePressureLoss, pure.OrificePressureLoss[float32], OrificePressureLossF32},
		{"orifice_loss_coefficient", pure.OrificeLossCoefficient[float64], OrificeLossCoefficient, pure.OrificeLossCoefficient[float32], OrificeLossCoefficientF32},
		{"isa_1932_nozzle_coefficient", pure.Isa1932NozzleCoefficient[float64], Isa1932NozzleCoefficient, pure.Isa1932NozzleCoefficient[float32], Isa1932NozzleCoefficientF32},
		{"long_radius_nozzle_coefficient", pure.LongRadiusNozzleCoefficient[float64], LongRadiusNozzleCoefficient, pure.LongRadiusNozzleCoefficient[float32], LongRadiusNozzleCoefficientF32},
		{"venturi_nozzle_coefficient", pure.VenturiNozzleCoefficient[float64], VenturiNozzleCoefficient, pure.VenturiNozzleCoefficient[float32], VenturiNozzleCoefficientF32},
		{"nozzle_expansibility", pure.NozzleExpansibility[float64], NozzleExpansibility, pure.NozzleExpansibility[float32], NozzleExpansibilityF32},
		{"orifice_coefficient", pure.OrificeCoefficient[float64], OrificeCoefficient, pure.OrificeCoefficient[float32], OrificeCoefficientF32},
		{"mass_flow", pure.MassFlow[float64], MassFlow, pure.MassFlow[float32], MassFlowF32},
		{"differential_pressure", pure.DifferentialPressure[float64], DifferentialPressure, pure.DifferentialPressure[float32], DifferentialPressureF32},
	}
}

func number(t testing.TB, s string) float64 {
	t.Helper()
	x, ok, err := fixture.Float(s)
	if err != nil || !ok {
		t.Fatalf("invalid fixture number %q: %v", s, err)
	}
	return x
}

func table(t testing.TB, file string) *fixture.Table {
	t.Helper()
	rows, err := fixture.Read("../testdata/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	return rows
}

func fixtureMeter(code int) pure.Meter {
	if code <= 2 {
		return pure.NewOrificeMeter(pure.Taps(code))
	}
	return pure.Meter{Kind: pure.MeterKind(code - 2)}
}

// invoke adapts fixture numbers to the public signature, including meter and taps types.
func invoke(t testing.TB, f any, row []string) (float64, error) {
	t.Helper()
	fn := reflect.ValueOf(f)
	args := make([]reflect.Value, fn.Type().NumIn())
	for i := range args {
		x := number(t, row[i+1])
		typ := fn.Type().In(i)
		if typ == reflect.TypeFor[pure.Meter]() {
			args[i] = reflect.ValueOf(fixtureMeter(int(x)))
		} else {
			args[i] = reflect.ValueOf(x).Convert(typ)
		}
	}
	out := fn.Call(args)
	y := out[0].Convert(reflect.TypeFor[float64]()).Float()
	if len(out) == 1 || out[1].IsNil() {
		return y, nil
	}
	err, ok := out[1].Interface().(error)
	if !ok {
		t.Fatal("result is not an error")
	}
	return y, err
}

func checkError(t *testing.T, want string, err error) {
	t.Helper()
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var invalid *pure.InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != name || invalid.Reason == "" {
			t.Fatalf("want %s, got %v", want, err)
		}
	} else if want == "NoConvergence" {
		var convergence *pure.NoConvergenceError
		if !errors.As(err, &convergence) || convergence.Reason == "" {
			t.Fatalf("want no convergence, got %v", err)
		}
	} else {
		var value *pure.NoValueError
		if !errors.As(err, &value) || value.Reason == "" {
			t.Fatalf("want no value, got %v", err)
		}
	}
}

// Given every wrapped function and fixture row, both implementations satisfy the oracle bound.
func TestFixtureAgreement(t *testing.T) {
	for _, precision := range []struct {
		file string
		f32  bool
		eps  float64
	}{
		{"values.tsv", false, 0x1p-52}, {"values_f32.tsv", true, 0x1p-23},
	} {
		rows := table(t, precision.file)
		equal, values := 0, 0
		withdrawn := withdrawnWhole(t)
		for _, pair := range functions() {
			if withdrawn[pair.name] {
				continue
			}
			t.Run(precision.file+"/"+pair.name, func(t *testing.T) {
				count := 0
				for _, row := range rows.Rows {
					if row[0] != pair.name {
						continue
					}
					if (row[0] == "mass_flow" || row[0] == "differential_pressure") && (row[1] == "3" || row[1] == "4" || row[1] == "5") {
						continue
					}
					count++
					goFn, cFn := pair.go64, pair.c64
					if precision.f32 {
						goFn, cFn = pair.go32, pair.c32
					}
					g, ge := invoke(t, goFn, row)
					c, ce := invoke(t, cFn, row)
					if row[8] != "-" {
						checkError(t, row[8], ge)
						checkError(t, row[8], ce)
						continue
					}
					if ge != nil || ce != nil {
						t.Fatalf("%v: Go %v, cgo %v", row[1:8], ge, ce)
					}
					oracle := number(t, row[9])
					bound := number(t, row[11]) * precision.eps * number(t, row[10])
					if !(math.Abs(g-oracle) <= bound && math.Abs(c-oracle) <= bound && math.Abs(g-c) <= 2*bound) {
						t.Fatalf("%v: Go %.17g, cgo %.17g, oracle %.17g, bound %g", row[1:8], g, c, oracle, bound)
					}
					values++
					if math.Float64bits(g) == math.Float64bits(c) {
						equal++
					}
				}
				if count == 0 {
					t.Fatal("no fixture rows")
				}
			})
		}
		t.Logf("%s: equal bits %d/%d value rows", precision.file, equal, values)
	}
}

type extraCase struct {
	name      string
	go64, c64 any
	go32, c32 any
	good, bad []float64
	badName   string
}

func extraCases() []extraCase {
	return []extraCase{
		{"contraction_beveled", pure.ContractionBeveled[float64], ContractionBeveled, pure.ContractionBeveled[float32], ContractionBeveledF32, []float64{0.2, 0.1, 0.05, 45}, []float64{0.2, 0.3, 0.05, 45}, "d2"},
		{"diffuser_curved", pure.DiffuserCurved[float64], DiffuserCurved, pure.DiffuserCurved[float32], DiffuserCurvedF32, []float64{0.1, 0.2, 0.3}, []float64{0.1, 0.2, -0.3}, "l"},
		{"diffuser_pipe_reducer", pure.DiffuserPipeReducer[float64], DiffuserPipeReducer, pure.DiffuserPipeReducer[float32], DiffuserPipeReducerF32, []float64{0.1, 0.2, 0.3, 0.02, 0.02}, []float64{0.1, 0.1, 0.3, 0.02, 0.02}, "d1"},
		{"entrance_beveled_orifice", pure.EntranceBeveledOrifice[float64], EntranceBeveledOrifice, pure.EntranceBeveledOrifice[float32], EntranceBeveledOrificeF32, []float64{0.2, 0.1, 0.05, 45}, []float64{0.2, 0.1, 0.05, 120}, "angle"},
		{"orifice_quarter_circle_coefficient", pure.OrificeQuarterCircleCoefficient[float64], OrificeQuarterCircleCoefficient, pure.OrificeQuarterCircleCoefficient[float32], OrificeQuarterCircleCoefficientF32, []float64{0.2, 0.1}, []float64{0.2, 0.2}, "d_o"},
		{"orifice_coefficient_from_loss", pure.OrificeCoefficientFromLoss[float64], OrificeCoefficientFromLoss, pure.OrificeCoefficientFromLoss[float32], OrificeCoefficientFromLossF32, []float64{0.2, 0.1, 3}, []float64{0.2, 0.1, -3}, "k"},
	}
}

func callExtra(t *testing.T, f any, args []float64) (float64, error) {
	t.Helper()
	fn := reflect.ValueOf(f)
	in := make([]reflect.Value, len(args))
	for i, x := range args {
		in[i] = reflect.ValueOf(x).Convert(fn.Type().In(i))
	}
	out := fn.Call(in)
	y := out[0].Convert(reflect.TypeFor[float64]()).Float()
	if out[1].IsNil() {
		return y, nil
	}
	err, ok := out[1].Interface().(error)
	if !ok {
		t.Fatal("result is not an error")
	}
	return y, err
}

// Given each extra cgo wrapper, when its f64 and F32 forms run, then values match the pure Go core and invalid arguments map to InvalidInput with the argument name.
func TestExtraWrappers(t *testing.T) {
	for _, c := range extraCases() {
		t.Run(c.name, func(t *testing.T) {
			for _, p := range []struct {
				eps     float64
				goF, cF any
			}{{0x1p-52, c.go64, c.c64}, {0x1p-23, c.go32, c.c32}} {
				g, ge := callExtra(t, p.goF, c.good)
				v, ce := callExtra(t, p.cF, c.good)
				if ge != nil || ce != nil {
					t.Fatalf("Go %v, cgo %v", ge, ce)
				}
				if g == 0 || math.Abs(g-v) > 64*p.eps*math.Abs(g) {
					t.Fatalf("Go %.17g, cgo %.17g", g, v)
				}
				_, ge = callExtra(t, p.goF, c.bad)
				_, ce = callExtra(t, p.cF, c.bad)
				checkError(t, "InvalidInput:"+c.badName, ge)
				checkError(t, "InvalidInput:"+c.badName, ce)
			}
		})
	}
}

// Given eight concurrent callers, each call retains its own value or error details.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for worker := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 32 {
				input := float64(worker + 1)
				want, we := pure.CvToKv(input)
				got, ge := CvToKv(input)
				if we != nil || ge != nil || got != want {
					t.Errorf("worker %d: got %g %v, want %g %v", worker, got, ge, want, we)
				}
				switch worker % 3 {
				case 0:
					_, ge = KToKv(-input, input)
					checkError(t, "InvalidInput:k", ge)
				case 1:
					_, ge = EntranceRounded(-input, input)
					checkError(t, "InvalidInput:d", ge)
				case 2:
					_, ge = OrificeCoefficient(input, -input, input, pure.TapsCorner)
					checkError(t, "InvalidInput:d_o", ge)
				}
			}
		}()
	}
	wg.Wait()
}

func benchmarkArgs(b *testing.B, name string) []float64 {
	b.Helper()
	for _, row := range table(b, "values.tsv").Rows {
		if row[0] != name || row[8] != "-" {
			continue
		}
		a := make([]float64, 0, 7)
		for _, field := range row[1:8] {
			if field != "-" {
				a = append(a, number(b, field))
			}
		}
		return a
	}
	b.Fatal("no good fixture row for " + name)
	return nil
}

var benchmarkValue float64

func benchmarkBasis(b *testing.B, f func(float64, float64, float64) (float64, error)) {
	a := benchmarkArgs(b, "change_k_basis")
	b.ResetTimer()
	for range b.N {
		y, err := f(a[0], a[1], a[2])
		if err != nil {
			b.Fatal(err)
		}
		benchmarkValue = y
	}
}

func benchmarkFlow(b *testing.B, f func(pure.Meter, float64, float64, float64, float64, float64, float64) (float64, error)) {
	a := benchmarkArgs(b, "mass_flow")
	m := fixtureMeter(int(a[0]))
	b.ResetTimer()
	for range b.N {
		y, err := f(m, a[1], a[2], a[3], a[4], a[5], a[6])
		if err != nil {
			b.Fatal(err)
		}
		benchmarkValue = y
	}
}

func BenchmarkChangeKBasisGo(b *testing.B)  { benchmarkBasis(b, pure.ChangeKBasis[float64]) }
func BenchmarkChangeKBasisCgo(b *testing.B) { benchmarkBasis(b, ChangeKBasis) }
func BenchmarkMassFlowGo(b *testing.B)      { benchmarkFlow(b, pure.MassFlow[float64]) }
func BenchmarkMassFlowCgo(b *testing.B)     { benchmarkFlow(b, MassFlow) }

// Given each ABI status, decoding preserves typed details or names the boundary failure.
func TestStatusErrors(t *testing.T) {
	if err := statusError(0, "", ""); err != nil {
		t.Fatal(err)
	}
	for _, code := range []int32{257, 2, 3} {
		err := statusError(code, "d_o", "reason from C")
		switch code {
		case 257:
			var e *pure.InvalidInputError
			if !errors.As(err, &e) || e.Name != "d_o" || e.Reason != "reason from C" {
				t.Fatal(err)
			}
		case 2:
			var e *pure.NoValueError
			if !errors.As(err, &e) || e.Reason != "reason from C" {
				t.Fatal(err)
			}
		case 3:
			var e *pure.NoConvergenceError
			if !errors.As(err, &e) || e.Reason != "reason from C" {
				t.Fatal(err)
			}
		}
	}
	for _, c := range []struct {
		code int32
		name string
	}{{4, "null_pointer"}, {5, "panic"}, {6, "unknown_error"}} {
		if err := statusError(c.code, "", ""); err == nil || !strings.Contains(err.Error(), c.name) {
			t.Fatalf("status %d: %v", c.code, err)
		}
	}
}
