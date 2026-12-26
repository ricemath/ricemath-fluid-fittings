package fluidfittings

import (
	"errors"
	"io/fs"
	"math"
	"reflect"
	"regexp"
	"strings"
	"testing"
)

func valveReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		name   string
		fn     any
		counts [3]int
	}{
		{"cv_to_kv", CvToKv[T], [3]int{14, 5, 9}},
		{"kv_to_cv", KvToCv[T], [3]int{14, 5, 9}},
		{"k_to_kv", KToKv[T], [3]int{66, 10, 0}},
		{"kv_to_k", KvToK[T], [3]int{73, 10, 0}},
		{"k_to_cv", KToCv[T], [3]int{66, 10, 0}},
		{"cv_to_k", CvToK[T], [3]int{73, 10, 0}},
	} {
		r := replay[T](t, tc.name, tc.fn)
		t.Logf("%s %s: %+v", fileOf[T](), tc.name, r)
		if r.skipped {
			continue
		}
		if [3]int{r.rows, r.errorRows, r.xRows} != tc.counts {
			t.Errorf("%s: %+v, want %v", tc.name, r, tc.counts)
		}
	}
}

func TestCvToKvReplayF64(t *testing.T) { valveReplay[float64](t) }
func TestCvToKvReplayF32(t *testing.T) { valveReplay[float32](t) }

func valveClose(a, b, k float64) bool { return math.Abs(a-b) <= k*0x1p-52*math.Abs(b) }

func TestKToKvKvToKCvToKRoundTrips(t *testing.T) {
	for _, d := range []float64{0.005, 0.05, 0.1, 1} {
		for _, k := range []float64{0.01, 0.5, 3, 400} {
			kv, err := KToKv(k, d)
			if err != nil {
				t.Fatal(err)
			}
			cv, err := KToCv(k, d)
			if err != nil {
				t.Fatal(err)
			}
			k1, err := KvToK(kv, d)
			if err != nil {
				t.Fatal(err)
			}
			k2, err := CvToK(cv, d)
			if err != nil {
				t.Fatal(err)
			}
			kv2, err := CvToKv(cv)
			if err != nil {
				t.Fatal(err)
			}
			cv2, err := KvToCv(kv)
			if err != nil {
				t.Fatal(err)
			}
			if !valveClose(k1, k, 16) || !valveClose(k2, k, 16) || !valveClose(kv2, kv, 8) || !valveClose(cv2, cv, 8) {
				t.Errorf("k=%v d=%v: %v %v %v %v", k, d, k1, k2, kv2, cv2)
			}
		}
	}
}

func TestKToKvKvToKScaling(t *testing.T) {
	base, err := KToKv(2.0, 0.1)
	if err != nil {
		t.Fatal(err)
	}
	a, err := KToKv(2.0, 0.2)
	if err != nil {
		t.Fatal(err)
	}
	b, err := KToKv(8.0, 0.1)
	if err != nil {
		t.Fatal(err)
	}
	k, err := KvToK(50.0, 0.1)
	if err != nil {
		t.Fatal(err)
	}
	c, err := KvToK(25.0, 0.1)
	if err != nil {
		t.Fatal(err)
	}
	if !valveClose(a, 4*base, 8) || !valveClose(b, 0.5*base, 8) || !valveClose(c, 4*k, 8) {
		t.Errorf("scaling: %v %v %v", a, b, c)
	}
}

func TestKToKvKvToKCvToKF32AgreesWithF64(t *testing.T) {
	for _, p := range [][2]float32{{0.25, 0.05}, {1.5, 0.1}, {30, 0.3}} {
		k, d := p[0], p[1]
		a1, err := KToKv(k, d)
		if err != nil {
			t.Fatal(err)
		}
		a2, err := KvToK(k, d)
		if err != nil {
			t.Fatal(err)
		}
		a3, err := CvToK(k, d)
		if err != nil {
			t.Fatal(err)
		}
		b1, err := KToKv(float64(k), float64(d))
		if err != nil {
			t.Fatal(err)
		}
		b2, err := KvToK(float64(k), float64(d))
		if err != nil {
			t.Fatal(err)
		}
		b3, err := CvToK(float64(k), float64(d))
		if err != nil {
			t.Fatal(err)
		}
		for i, pair := range [][2]float64{{float64(a1), b1}, {float64(a2), b2}, {float64(a3), b3}} {
			if math.Abs(pair[0]-pair[1])/math.Abs(pair[1]) >= 16*0x1p-23 {
				t.Errorf("k=%v d=%v #%d: %v", k, d, i, pair)
			}
		}
	}
}

func TestCvToKvKToKvKvToKInputChecks(t *testing.T) {
	check := func(err error, name string) {
		t.Helper()
		var bad *InvalidInputError
		if !errors.As(err, &bad) || bad.Name != name {
			t.Errorf("want %s: %v", name, err)
		}
	}
	_, err := KToKv(math.NaN(), -1.0)
	check(err, "k")
	_, err = KvToK(float32(1), 0)
	check(err, "d")
	_, err = CvToKv(math.Inf(1))
	check(err, "cv")
	_, err = CvToK(1.0, 0)
	check(err, "d")
	_, err = KvToCv(0.0)
	check(err, "kv")
}

func TestKvPerCvConstants(t *testing.T) {
	if math.Float64bits(valvePsiPa) != math.Float64bits(6894.757293168361) {
		t.Errorf("psi %v", valvePsiPa)
	}
	if math.Abs(kvPerCv[float64]()-0.8649776554423018) >= 1e-15 || math.Abs(kvArea[float64]()-2827.433388230814) >= 1e-11 {
		t.Errorf("constants %v %v", kvPerCv[float64](), kvArea[float64]())
	}
}

var rustNames = map[string]any{
	"change_k_basis": ChangeKBasis[float64], "pressure_drop": PressureDrop[float64],
	"k_from_pressure_drop": KFromPressureDrop[float64],
	"bend_rounded":         BendRounded[float64], "bend_miter": BendMiter[float64],
	"contraction_sudden": ContractionSudden[float64], "contraction_rounded": ContractionRounded[float64],
	"contraction_conical": ContractionConical[float64], "contraction_beveled": ContractionBeveled[float64],
	"diffuser_conical": DiffuserConical[float64], "diffuser_curved": DiffuserCurved[float64],
	"diffuser_pipe_reducer": DiffuserPipeReducer[float64],
	"entrance_sharp":        EntranceSharp[float64], "entrance_rounded": EntranceRounded[float64],
	"entrance_angled": EntranceAngled[float64], "entrance_beveled": EntranceBeveled[float64],
	"entrance_beveled_orifice": EntranceBeveledOrifice[float64], "entrance_distance": EntranceDistance[float64],
	"exit_normal": ExitNormal[float64], "expansion_sudden": ExpansionSudden[float64],
	"mass_flow": MassFlow[float64], "differential_pressure": DifferentialPressure[float64],
	"isa_1932_nozzle_coefficient":        Isa1932NozzleCoefficient[float64],
	"long_radius_nozzle_coefficient":     LongRadiusNozzleCoefficient[float64],
	"venturi_nozzle_coefficient":         VenturiNozzleCoefficient[float64],
	"nozzle_expansibility":               NozzleExpansibility[float64],
	"orifice_coefficient":                OrificeCoefficient[float64],
	"orifice_expansibility":              OrificeExpansibility[float64],
	"orifice_pressure_loss":              OrificePressureLoss[float64],
	"orifice_loss_coefficient":           OrificeLossCoefficient[float64],
	"orifice_quarter_circle_coefficient": OrificeQuarterCircleCoefficient[float64],
	"orifice_coefficient_from_loss":      OrificeCoefficientFromLoss[float64],
	"cv_to_kv":                           CvToKv[float64], "kv_to_cv": KvToCv[float64], "k_to_kv": KToKv[float64],
	"kv_to_k": KvToK[float64], "k_to_cv": KToCv[float64], "cv_to_k": CvToK[float64],
}

// pendingGo lists the full name of each Rust function of src/uncertain/ (the uncertain forms)
// that Go does not have yet. The Go row for uncertain numbers empties this list.
var pendingGo = []string{
	"bend_miter_propagate", "bend_miter_u", "bend_rounded_propagate", "bend_rounded_u",
	"change_k_basis_propagate", "change_k_basis_u", "contraction_beveled_propagate",
	"contraction_beveled_u", "contraction_conical_propagate", "contraction_conical_u",
	"contraction_rounded_propagate", "contraction_rounded_u", "contraction_sudden_propagate",
	"contraction_sudden_u", "cv_to_k_propagate", "cv_to_k_u", "cv_to_kv_propagate", "cv_to_kv_u",
	"differential_pressure_propagate", "differential_pressure_u", "diffuser_conical_propagate",
	"diffuser_conical_u", "diffuser_curved_propagate", "diffuser_curved_u",
	"diffuser_pipe_reducer_propagate", "diffuser_pipe_reducer_u", "entrance_angled_propagate",
	"entrance_angled_u", "entrance_beveled_orifice_propagate", "entrance_beveled_orifice_u",
	"entrance_beveled_propagate", "entrance_beveled_u", "entrance_distance_propagate",
	"entrance_distance_u", "entrance_rounded_propagate", "entrance_rounded_u",
	"expansion_sudden_propagate", "expansion_sudden_u", "isa_1932_nozzle_coefficient_propagate",
	"isa_1932_nozzle_coefficient_u", "k_from_pressure_drop_propagate", "k_from_pressure_drop_u",
	"k_to_cv_propagate", "k_to_cv_u", "k_to_kv_propagate", "k_to_kv_u", "kv_to_cv_propagate",
	"kv_to_cv_u", "kv_to_k_propagate", "kv_to_k_u", "long_radius_nozzle_coefficient_propagate",
	"long_radius_nozzle_coefficient_u", "mass_flow_propagate", "mass_flow_u",
	"nozzle_expansibility_propagate", "nozzle_expansibility_u",
	"orifice_coefficient_from_loss_propagate", "orifice_coefficient_from_loss_u",
	"orifice_coefficient_propagate", "orifice_coefficient_u", "orifice_expansibility_propagate",
	"orifice_expansibility_u", "orifice_loss_coefficient_propagate", "orifice_loss_coefficient_u",
	"orifice_pressure_loss_propagate", "orifice_pressure_loss_u",
	"orifice_quarter_circle_coefficient_propagate", "orifice_quarter_circle_coefficient_u",
	"pressure_drop_propagate", "pressure_drop_u", "venturi_nozzle_coefficient_propagate",
	"venturi_nozzle_coefficient_u",
}

// publicFns collects the names of the pub fn items before the test module of each file.
func publicFns(t *testing.T, dir fs.FS, files []string, re *regexp.Regexp) map[string]bool {
	t.Helper()
	found := map[string]bool{}
	for _, f := range files {
		data, err := fs.ReadFile(dir, f)
		if err != nil {
			t.Fatal(err)
		}
		src, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, m := range re.FindAllStringSubmatch(src, -1) {
			found[m[1]] = true
		}
	}
	return found
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	sources := repoDir(t, "src")
	files, err := fs.Glob(sources, "*.rs")
	if err != nil || len(files) == 0 {
		t.Fatalf("no sources: %v", err)
	}
	re := regexp.MustCompile(`(?m)^pub fn (\w+)`)
	found := publicFns(t, sources, files, re)
	for name := range found {
		if rustNames[name] == nil {
			t.Errorf("Rust function %s has no Go port", name)
		}
	}
	for name, fn := range rustNames {
		if !found[name] {
			t.Errorf("map entry %s is not a Rust function", name)
		}
		if reflect.TypeOf(fn).Kind() != reflect.Func {
			t.Errorf("%s is not a function", name)
		}
	}
	uncertain := repoDir(t, "src/uncertain")
	ufiles, err := fs.Glob(uncertain, "*.rs")
	if err != nil || len(ufiles) == 0 {
		t.Fatalf("no uncertain sources: %v", err)
	}
	foundU := publicFns(t, uncertain, ufiles, re)
	pending := map[string]bool{}
	for _, name := range pendingGo {
		pending[name] = true
		if !foundU[name] && !found[name] {
			t.Errorf("pendingGo name %s is no longer a Rust function", name)
		}
		if rustNames[name] != nil {
			t.Errorf("pendingGo name %s has a Go function: remove it from the list", name)
		}
	}
	for name := range foundU {
		if rustNames[name] == nil && !pending[name] {
			t.Errorf("Rust function %s has no Go port and is not in pendingGo", name)
		}
	}
	if len(found) != 38 {
		t.Errorf("%d Rust functions, want 38", len(found))
	}
}
