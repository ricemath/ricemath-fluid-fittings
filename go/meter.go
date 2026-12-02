package fluidfittings

// Taps selects dimensionless orifice tap distances L1 and L2 without errors.
type Taps int

// Tap arrangements define dimensionless L1 and L2 distances.
const (
	TapsCorner    Taps = iota // TapsCorner sets L1=L2=0 (dimensionless).
	TapsFlange                // TapsFlange sets L1=L2=0.0254 m/D (dimensionless).
	TapsDAndHalfD             // TapsDAndHalfD sets L1=1 and L2=0.47 (dimensionless).
)

// String returns the unitless fixture tap name, or "unknown", without errors.
func (t Taps) String() string {
	names := [...]string{"corner", "flange", "d_and_half_d"}
	if t < 0 || int(t) >= len(names) {
		return "unknown"
	}
	return names[t]
}

// MeterKind selects a dimensionless discharge-coefficient correlation without errors.
type MeterKind int

// Meter kinds identify the available discharge-coefficient correlations.
const (
	MeterOrifice          MeterKind = iota // MeterOrifice selects the square-edged orifice correlation with Meter.Taps.
	MeterIsa1932Nozzle                     // MeterIsa1932Nozzle selects the ISA 1932 nozzle correlation.
	MeterLongRadiusNozzle                  // MeterLongRadiusNozzle selects the long radius nozzle correlation.
	MeterVenturiNozzle                     // MeterVenturiNozzle selects the venturi nozzle correlation.
)

// Meter selects a unitless correlation and taps (only for MeterOrifice) without errors.
type Meter struct {
	Kind MeterKind
	Taps Taps
}

// NewOrificeMeter selects the unitless orifice correlation and taps without errors.
func NewOrificeMeter(taps Taps) Meter { return Meter{Kind: MeterOrifice, Taps: taps} }

// NewIsa1932NozzleMeter selects the unitless ISA 1932 correlation without errors.
func NewIsa1932NozzleMeter() Meter { return Meter{Kind: MeterIsa1932Nozzle} }

// NewLongRadiusNozzleMeter selects the unitless long radius correlation without errors.
func NewLongRadiusNozzleMeter() Meter { return Meter{Kind: MeterLongRadiusNozzle} }

// NewVenturiNozzleMeter selects the unitless venturi nozzle correlation without errors.
func NewVenturiNozzleMeter() Meter { return Meter{Kind: MeterVenturiNozzle} }
