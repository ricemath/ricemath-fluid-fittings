package fluidfittings

import (
	"bytes"
	"errors"
	"math"
	"os"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

type (
	m64 = Measured[float64]
	u64 = Uncertain[float64]
)

// apiCase lists one in-scope function: valid nominal inputs, the plain call,
// the U form and the Propagate form.
type apiCase struct {
	name  string
	x     []float64
	plain func(x []float64) (float64, error)
	u     func(m []m64) (u64, error)
	prop  func(x, s []float64, c [][]float64) (u64, error)
}

var orificeMeter = NewOrificeMeter(TapsCorner)

func apiCases0() []apiCase {
	return []apiCase{
		{
			"change_k_basis",
			[]float64{0.5, 0.1, 0.05},
			func(x []float64) (float64, error) { return ChangeKBasis(x[0], x[1], x[2]) },
			func(m []m64) (u64, error) { return ChangeKBasisU(m[0], m[1], m[2]) },
			ChangeKBasisPropagate[float64],
		},
		{
			"pressure_drop",
			[]float64{1, 1000, 2},
			func(x []float64) (float64, error) { return PressureDrop(x[0], x[1], x[2]) },
			func(m []m64) (u64, error) { return PressureDropU(m[0], m[1], m[2]) },
			PressureDropPropagate[float64],
		},
		{
			"k_from_pressure_drop",
			[]float64{2000, 1000, 2},
			func(x []float64) (float64, error) { return KFromPressureDrop(x[0], x[1], x[2]) },
			func(m []m64) (u64, error) { return KFromPressureDropU(m[0], m[1], m[2]) },
			KFromPressureDropPropagate[float64],
		},
		{
			"bend_rounded",
			[]float64{0.1, 0.15, 90, 0.02},
			func(x []float64) (float64, error) { return BendRounded(x[0], x[1], x[2], x[3]) },
			func(m []m64) (u64, error) { return BendRoundedU(m[0], m[1], m[2], m[3]) },
			BendRoundedPropagate[float64],
		},
		{
			"bend_miter",
			[]float64{90},
			func(x []float64) (float64, error) { return BendMiter(x[0]) },
			func(m []m64) (u64, error) { return BendMiterU(m[0]) },
			BendMiterPropagate[float64],
		},
		{
			"contraction_sudden",
			[]float64{0.1, 0.05},
			func(x []float64) (float64, error) { return ContractionSudden(x[0], x[1]) },
			func(m []m64) (u64, error) { return ContractionSuddenU(m[0], m[1]) },
			ContractionSuddenPropagate[float64],
		},
		{
			"contraction_rounded",
			[]float64{0.1, 0.05, 0.01},
			func(x []float64) (float64, error) { return ContractionRounded(x[0], x[1], x[2]) },
			func(m []m64) (u64, error) { return ContractionRoundedU(m[0], m[1], m[2]) },
			ContractionRoundedPropagate[float64],
		},
		{
			"contraction_conical",
			[]float64{0.1, 0.05, 30, 0.02},
			func(x []float64) (float64, error) { return ContractionConical(x[0], x[1], x[2], x[3]) },
			func(m []m64) (u64, error) { return ContractionConicalU(m[0], m[1], m[2], m[3]) },
			ContractionConicalPropagate[float64],
		},
		{
			"contraction_beveled",
			[]float64{0.1, 0.05, 0.05, 30},
			func(x []float64) (float64, error) { return ContractionBeveled(x[0], x[1], x[2], x[3]) },
			func(m []m64) (u64, error) { return ContractionBeveledU(m[0], m[1], m[2], m[3]) },
			ContractionBeveledPropagate[float64],
		},
	}
}

func apiCases1() []apiCase {
	return []apiCase{
		{
			"diffuser_conical",
			[]float64{0.05, 0.1, 10, 0.02},
			func(x []float64) (float64, error) { return DiffuserConical(x[0], x[1], x[2], x[3]) },
			func(m []m64) (u64, error) { return DiffuserConicalU(m[0], m[1], m[2], m[3]) },
			DiffuserConicalPropagate[float64],
		},
		{
			"diffuser_curved",
			[]float64{0.05, 0.1, 0.2},
			func(x []float64) (float64, error) { return DiffuserCurved(x[0], x[1], x[2]) },
			func(m []m64) (u64, error) { return DiffuserCurvedU(m[0], m[1], m[2]) },
			DiffuserCurvedPropagate[float64],
		},
		{
			"diffuser_pipe_reducer",
			[]float64{0.05, 0.1, 0.3, 0.02, 0.02},
			func(x []float64) (float64, error) { return DiffuserPipeReducer(x[0], x[1], x[2], x[3], x[4]) },
			func(m []m64) (u64, error) { return DiffuserPipeReducerU(m[0], m[1], m[2], m[3], m[4]) },
			DiffuserPipeReducerPropagate[float64],
		},
		{
			"entrance_rounded",
			[]float64{0.1, 0.02},
			func(x []float64) (float64, error) { return EntranceRounded(x[0], x[1]) },
			func(m []m64) (u64, error) { return EntranceRoundedU(m[0], m[1]) },
			EntranceRoundedPropagate[float64],
		},
		{
			"entrance_angled",
			[]float64{45},
			func(x []float64) (float64, error) { return EntranceAngled(x[0]) },
			func(m []m64) (u64, error) { return EntranceAngledU(m[0]) },
			EntranceAngledPropagate[float64],
		},
		{
			"entrance_beveled",
			[]float64{0.1, 0.02, 45},
			func(x []float64) (float64, error) { return EntranceBeveled(x[0], x[1], x[2]) },
			func(m []m64) (u64, error) { return EntranceBeveledU(m[0], m[1], m[2]) },
			EntranceBeveledPropagate[float64],
		},
		{
			"entrance_beveled_orifice",
			[]float64{0.1, 0.05, 0.02, 45},
			func(x []float64) (float64, error) { return EntranceBeveledOrifice(x[0], x[1], x[2], x[3]) },
			func(m []m64) (u64, error) { return EntranceBeveledOrificeU(m[0], m[1], m[2], m[3]) },
			EntranceBeveledOrificePropagate[float64],
		},
		{
			"entrance_distance",
			[]float64{0.1, 0.002},
			func(x []float64) (float64, error) { return EntranceDistance(x[0], x[1]) },
			func(m []m64) (u64, error) { return EntranceDistanceU(m[0], m[1]) },
			EntranceDistancePropagate[float64],
		},
		{
			"expansion_sudden",
			[]float64{0.05, 0.1},
			func(x []float64) (float64, error) { return ExpansionSudden(x[0], x[1]) },
			func(m []m64) (u64, error) { return ExpansionSuddenU(m[0], m[1]) },
			ExpansionSuddenPropagate[float64],
		},
	}
}

func apiCases2() []apiCase {
	return []apiCase{
		{
			"mass_flow",
			[]float64{0.1, 0.05, 10000, 1000, 0.001, 1},
			func(x []float64) (float64, error) { return MassFlow(orificeMeter, x[0], x[1], x[2], x[3], x[4], x[5]) },
			func(m []m64) (u64, error) { return MassFlowU(orificeMeter, m[0], m[1], m[2], m[3], m[4], m[5]) },
			func(x, s []float64, c [][]float64) (u64, error) { return MassFlowPropagate(orificeMeter, x, s, c) },
		},
		{
			"differential_pressure",
			[]float64{0.1, 0.05, 5, 1000, 0.001, 1},
			func(x []float64) (float64, error) {
				return DifferentialPressure(orificeMeter, x[0], x[1], x[2], x[3], x[4], x[5])
			},
			func(m []m64) (u64, error) {
				return DifferentialPressureU(orificeMeter, m[0], m[1], m[2], m[3], m[4], m[5])
			},
			func(x, s []float64, c [][]float64) (u64, error) {
				return DifferentialPressurePropagate(orificeMeter, x, s, c)
			},
		},
		{
			"isa_1932_nozzle_coefficient",
			[]float64{0.1, 0.05, 1e6},
			func(x []float64) (float64, error) { return Isa1932NozzleCoefficient(x[0], x[1], x[2]) },
			func(m []m64) (u64, error) { return Isa1932NozzleCoefficientU(m[0], m[1], m[2]) },
			Isa1932NozzleCoefficientPropagate[float64],
		},
		{
			"long_radius_nozzle_coefficient",
			[]float64{0.1, 0.05, 1e6},
			func(x []float64) (float64, error) { return LongRadiusNozzleCoefficient(x[0], x[1], x[2]) },
			func(m []m64) (u64, error) { return LongRadiusNozzleCoefficientU(m[0], m[1], m[2]) },
			LongRadiusNozzleCoefficientPropagate[float64],
		},
		{
			"venturi_nozzle_coefficient",
			[]float64{0.1, 0.05},
			func(x []float64) (float64, error) { return VenturiNozzleCoefficient(x[0], x[1]) },
			func(m []m64) (u64, error) { return VenturiNozzleCoefficientU(m[0], m[1]) },
			VenturiNozzleCoefficientPropagate[float64],
		},
		{
			"nozzle_expansibility",
			[]float64{0.1, 0.05, 2e5, 1.8e5, 1.4},
			func(x []float64) (float64, error) { return NozzleExpansibility(x[0], x[1], x[2], x[3], x[4]) },
			func(m []m64) (u64, error) { return NozzleExpansibilityU(m[0], m[1], m[2], m[3], m[4]) },
			NozzleExpansibilityPropagate[float64],
		},
		{
			"orifice_coefficient",
			[]float64{0.1, 0.05, 1e5},
			func(x []float64) (float64, error) { return OrificeCoefficient(x[0], x[1], x[2], TapsCorner) },
			func(m []m64) (u64, error) { return OrificeCoefficientU(m[0], m[1], m[2], TapsCorner) },
			func(x, s []float64, c [][]float64) (u64, error) {
				return OrificeCoefficientPropagate(x, s, TapsCorner, c)
			},
		},
		{
			"orifice_expansibility",
			[]float64{0.1, 0.05, 2e5, 1.8e5, 1.4},
			func(x []float64) (float64, error) { return OrificeExpansibility(x[0], x[1], x[2], x[3], x[4]) },
			func(m []m64) (u64, error) { return OrificeExpansibilityU(m[0], m[1], m[2], m[3], m[4]) },
			OrificeExpansibilityPropagate[float64],
		},
		{
			"orifice_pressure_loss",
			[]float64{0.1, 0.05, 0.6, 10000},
			func(x []float64) (float64, error) { return OrificePressureLoss(x[0], x[1], x[2], x[3]) },
			func(m []m64) (u64, error) { return OrificePressureLossU(m[0], m[1], m[2], m[3]) },
			OrificePressureLossPropagate[float64],
		},
	}
}

func apiCases3() []apiCase {
	return []apiCase{
		{
			"orifice_loss_coefficient",
			[]float64{0.1, 0.05, 0.6},
			func(x []float64) (float64, error) { return OrificeLossCoefficient(x[0], x[1], x[2]) },
			func(m []m64) (u64, error) { return OrificeLossCoefficientU(m[0], m[1], m[2]) },
			OrificeLossCoefficientPropagate[float64],
		},
		{
			"orifice_quarter_circle_coefficient",
			[]float64{0.1, 0.05},
			func(x []float64) (float64, error) { return OrificeQuarterCircleCoefficient(x[0], x[1]) },
			func(m []m64) (u64, error) { return OrificeQuarterCircleCoefficientU(m[0], m[1]) },
			OrificeQuarterCircleCoefficientPropagate[float64],
		},
		{
			"orifice_coefficient_from_loss",
			[]float64{0.1, 0.05, 10},
			func(x []float64) (float64, error) { return OrificeCoefficientFromLoss(x[0], x[1], x[2]) },
			func(m []m64) (u64, error) { return OrificeCoefficientFromLossU(m[0], m[1], m[2]) },
			OrificeCoefficientFromLossPropagate[float64],
		},
		{
			"cv_to_kv",
			[]float64{5},
			func(x []float64) (float64, error) { return CvToKv(x[0]) },
			func(m []m64) (u64, error) { return CvToKvU(m[0]) },
			CvToKvPropagate[float64],
		},
		{
			"kv_to_cv",
			[]float64{5},
			func(x []float64) (float64, error) { return KvToCv(x[0]) },
			func(m []m64) (u64, error) { return KvToCvU(m[0]) },
			KvToCvPropagate[float64],
		},
		{
			"k_to_kv",
			[]float64{2, 0.05},
			func(x []float64) (float64, error) { return KToKv(x[0], x[1]) },
			func(m []m64) (u64, error) { return KToKvU(m[0], m[1]) },
			KToKvPropagate[float64],
		},
		{
			"kv_to_k",
			[]float64{20, 0.05},
			func(x []float64) (float64, error) { return KvToK(x[0], x[1]) },
			func(m []m64) (u64, error) { return KvToKU(m[0], m[1]) },
			KvToKPropagate[float64],
		},
		{
			"k_to_cv",
			[]float64{2, 0.05},
			func(x []float64) (float64, error) { return KToCv(x[0], x[1]) },
			func(m []m64) (u64, error) { return KToCvU(m[0], m[1]) },
			KToCvPropagate[float64],
		},
		{
			"cv_to_k",
			[]float64{5, 0.05},
			func(x []float64) (float64, error) { return CvToK(x[0], x[1]) },
			func(m []m64) (u64, error) { return CvToKU(m[0], m[1]) },
			CvToKPropagate[float64],
		},
	}
}

func apiCases() []apiCase {
	all := make([]apiCase, 0, 64)
	all = append(all, apiCases0()...)
	all = append(all, apiCases1()...)
	all = append(all, apiCases2()...)
	all = append(all, apiCases3()...)
	return all
}

func relSD(x []float64, f float64) []float64 {
	s := make([]float64, len(x))
	for i, v := range x {
		s[i] = math.Abs(v) * f
	}
	return s
}

func measured(x, s []float64) []m64 {
	m := make([]m64, len(x))
	for i := range x {
		m[i] = m64{Value: x[i], StdDev: s[i]}
	}
	return m
}

func identity(n int) [][]float64 {
	r := make([][]float64, n)
	for i := range r {
		r[i] = make([]float64, n)
		r[i][i] = 1
	}
	return r
}

func TestScopeIsCovered(t *testing.T) {
	doc := repoFile(t, "docs/uncertainty-scope.md")
	have := map[string]bool{}
	for _, c := range apiCases() {
		have[c.name+"_u"], have[c.name+"_propagate"] = true, true
	}
	row := regexp.MustCompile("(?m)^\\| `([a-z0-9_]+_(?:u|propagate))` \\| in scope")
	found := 0
	for _, mt := range row.FindAllStringSubmatch(string(doc), -1) {
		found++
		if !have[mt[1]] {
			t.Errorf("in-scope function %s has no Go form", mt[1])
		}
	}
	if found != 2*len(apiCases()) {
		t.Errorf("scope lists %d forms, Go covers %d", found, 2*len(apiCases()))
	}
}

func TestNominalBitsExactAndIdentity(t *testing.T) {
	for _, c := range apiCases() {
		want, err := c.plain(c.x)
		if err != nil {
			t.Fatalf("%s: plain: %v", c.name, err)
		}
		exact, err := c.prop(c.x, make([]float64, len(c.x)), nil)
		if err != nil || exact.Value != want || exact.StdDev != 0 {
			t.Errorf("%s: exact inputs: %v %v", c.name, exact, err)
		}
		s := relSD(c.x, 1e-4)
		a, errA := c.prop(c.x, s, nil)
		b, errB := c.prop(c.x, s, identity(len(c.x)))
		if errA != nil || errB != nil {
			t.Errorf("%s: %v %v", c.name, errA, errB)
			continue
		}
		if math.Float64bits(a.Value) != math.Float64bits(want) || math.Float64bits(b.Value) != math.Float64bits(want) {
			t.Errorf("%s: nominal bits differ", c.name)
		}
		if a.StdDev != b.StdDev || !(a.StdDev > 0) {
			t.Errorf("%s: omitted correlation %v, identity %v", c.name, a.StdDev, b.StdDev)
		}
		u, err := c.u(measured(c.x, s))
		if err != nil || u.Value != a.Value || u.StdDev != a.StdDev {
			t.Errorf("%s: U form differs from Propagate: %v %v", c.name, u, err)
		}
		if len(a.Gradient) != len(c.x) {
			t.Errorf("%s: gradient has %d entries", c.name, len(a.Gradient))
		}
	}
}

func TestFloat32Nominal(t *testing.T) {
	want, err := ChangeKBasis[float32](0.5, 0.1, 0.05)
	if err != nil {
		t.Fatal(err)
	}
	got, err := ChangeKBasisU(Exact[float32](0.5), Exact[float32](0.1), Exact[float32](0.05))
	if err != nil || got.Value != want || got.StdDev != 0 {
		t.Errorf("float32: %v %v", got, err)
	}
}

func TestReplayUncertaintyReference(t *testing.T) {
	data, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	byName := map[string]apiCase{}
	for _, c := range apiCases() {
		byName[c.name] = c
	}
	near := func(got, want float64) bool { return math.Abs(got-want) <= 1e-9*math.Abs(want) }
	rows := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		cells := strings.Split(line, "\t")
		c, ok := byName[cells[0]]
		if !ok {
			t.Fatalf("unknown function %s", cells[0])
		}
		wantValue, err := strconv.ParseFloat(cells[1], 64)
		if err != nil {
			t.Fatalf("value %q: %v", cells[1], err)
		}
		var x, want []float64
		for i := 2; i+1 < len(cells); i += 2 {
			a, errA := strconv.ParseFloat(cells[i], 64)
			g, errG := strconv.ParseFloat(cells[i+1], 64)
			if errA != nil || errG != nil {
				t.Fatalf("cells %q %q: %v %v", cells[i], cells[i+1], errA, errG)
			}
			x, want = append(x, a), append(want, g)
		}
		r, err := c.prop(x, make([]float64, len(x)), nil)
		if err != nil {
			t.Fatalf("%s: %v", line, err)
		}
		if !near(r.Value, wantValue) {
			t.Errorf("%s: value %v", cells[0], r.Value)
		}
		for i, w := range want {
			if !near(float64(r.Gradient[i]), w) {
				t.Errorf("%s: d/dx%d %v, want %v", cells[0], i, r.Gradient[i], w)
			}
		}
		rows++
	}
	if rows != 39 {
		t.Errorf("replayed %d rows, want 39", rows)
	}
}

func TestDiagnosticsMatchRust(t *testing.T) {
	c := apiCases()[0]
	s := []float64{0.01, -1, 0}
	_, err := c.prop(c.x, s, nil)
	var se *StdDevError
	if !errors.As(err, &se) || se.Input != "d1" || !errors.Is(err, ErrInvalidInput) {
		t.Errorf("negative std_dev: %v", err)
	}
	_, err = c.u(measured(c.x, []float64{0, 0, math.NaN()}))
	if !errors.As(err, &se) || se.Input != "d2" {
		t.Errorf("NaN std_dev: %v", err)
	}
	bad := []float64{-0.1, 0.1, 0.05}
	_, plainErr := c.plain(bad)
	_, err = c.prop(bad, make([]float64, 3), nil)
	var ie *InvalidInputError
	if !errors.As(err, &ie) || err.Error() != plainErr.Error() {
		t.Errorf("plain error not kept: %v vs %v", err, plainErr)
	}
	_, err = c.prop(c.x, relSD(c.x, 0.01), [][]float64{{1, 2, 0}, {2, 1, 0}, {0, 0, 1}})
	var ce *CorrelationError
	if !errors.As(err, &ce) {
		t.Errorf("bad correlation: %v", err)
	}
	_, err = c.prop(c.x[:2], []float64{0, 0}, nil)
	if !errors.As(err, &ie) {
		t.Errorf("short slices: %v", err)
	}
	r, err := c.prop(c.x, []float64{0.3, 0, 0}, nil)
	if err != nil || r.Warning == nil || r.Warning.Input != "k1" || !strings.Contains(r.String(), "near_limit: k1") || !(r.StdDev > 0) {
		t.Errorf("near limit: %v %v", r, err)
	}
}

func TestSeamBehavior(t *testing.T) {
	// Orifice coefficient: d within two standard deviations of 0.07112.
	r, err := OrificeCoefficientPropagate([]float64{0.0712, 0.035, 1e5}, []float64{0.001, 0, 0}, TapsCorner, nil)
	if err != nil || r.Warning == nil || r.Warning.Input != "d" || !(r.StdDev > 0) {
		t.Errorf("orifice seam: %v %v", r, err)
	}
	far, err := OrificeCoefficientPropagate([]float64{0.1, 0.05, 1e5}, []float64{0.001, 0, 0}, TapsCorner, nil)
	if err != nil || far.Warning != nil {
		t.Errorf("orifice far from seam: %v %v", far, err)
	}
	// Diffuser: angle near 20 degrees names the angle.
	d, err := DiffuserConicalPropagate([]float64{0.05, 0.1, 20, 0.02}, []float64{0, 0, 0.5, 0}, nil)
	if err != nil && !errors.Is(err, ErrNoValue) {
		t.Errorf("diffuser seam: %v", err)
	}
	if err == nil && (d.Warning == nil || d.Warning.Input != "angle") {
		t.Errorf("diffuser seam warning: %v", d)
	}
	// A jump gives an unavailable output with an inspectable error.
	j, err := ContractionBeveledPropagate([]float64{0.1, 0.0999999, 0.05, 30}, []float64{0, 0.001, 0, 0}, nil)
	var ue *UnavailableError
	if err != nil && (!errors.As(err, &ue) || !errors.Is(j.Err, ErrNoValue) || !math.IsNaN(j.Value)) {
		t.Errorf("jump: %v %v", j, err)
	}
}

func TestReferenceCopyEqualsSource(t *testing.T) {
	src := repoFile(t, "tests/data/uncertain_reference.tsv")
	cp, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(src, cp) {
		t.Error("go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv")
	}
}
