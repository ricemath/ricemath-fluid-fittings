package fluidfittings

// Taps selects dimensionless tap distances L1 and L2 in the orifice correlation.
// Selection performs no calculation and returns no error.
type Taps int

const (
	// TapsCorner sets L1=L2=0 (dimensionless).
	TapsCorner Taps = iota
	// TapsFlange sets L1=L2=0.0254 m/D (dimensionless).
	TapsFlange
	// TapsDAndHalfD sets L1=1 and L2=0.47 (dimensionless).
	TapsDAndHalfD
)

// String returns the fixture name of the tap arrangement, or "unknown".
// It performs no numerical calculation, uses no units, and returns no error.
func (t Taps) String() string {
	switch t {
	case TapsCorner:
		return "corner"
	case TapsFlange:
		return "flange"
	case TapsDAndHalfD:
		return "d_and_half_d"
	default:
		return "unknown"
	}
}

// MeterKind selects the dimensionless discharge-coefficient correlation.
// Selection performs no calculation and returns no error.
type MeterKind int

const (
	// MeterOrifice selects the square-edged orifice correlation with Meter.Taps.
	MeterOrifice MeterKind = iota
	// MeterIsa1932Nozzle selects the ISA 1932 nozzle correlation.
	MeterIsa1932Nozzle
	// MeterLongRadiusNozzle selects the long radius nozzle correlation.
	MeterLongRadiusNozzle
	// MeterVenturiNozzle selects the venturi nozzle correlation.
	MeterVenturiNozzle
)

// Meter identifies a discharge-coefficient correlation and its pressure taps.
// Taps applies only to MeterOrifice. Meter stores no measured quantities,
// performs no calculation, and returns no error.
type Meter struct {
	Kind MeterKind
	Taps Taps
}

// NewOrificeMeter selects the orifice correlation with the given taps.
// It performs no calculation, uses no units, and returns no error.
func NewOrificeMeter(taps Taps) Meter { return Meter{Kind: MeterOrifice, Taps: taps} }

// NewIsa1932NozzleMeter selects the ISA 1932 correlation.
// It performs no calculation, uses no units, and returns no error.
func NewIsa1932NozzleMeter() Meter { return Meter{Kind: MeterIsa1932Nozzle} }

// NewLongRadiusNozzleMeter selects the long radius correlation.
// It performs no calculation, uses no units, and returns no error.
func NewLongRadiusNozzleMeter() Meter { return Meter{Kind: MeterLongRadiusNozzle} }

// NewVenturiNozzleMeter selects the venturi nozzle correlation.
// It performs no calculation, uses no units, and returns no error.
func NewVenturiNozzleMeter() Meter { return Meter{Kind: MeterVenturiNozzle} }
