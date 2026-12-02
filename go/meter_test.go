package fluidfittings

import "testing"

func TestMeterCompare(t *testing.T) {
	for _, tc := range []struct {
		a, b  Meter
		equal bool
	}{
		{NewOrificeMeter(TapsFlange), NewOrificeMeter(TapsFlange), true},
		{NewOrificeMeter(TapsCorner), NewOrificeMeter(TapsDAndHalfD), false},
		{NewIsa1932NozzleMeter(), NewLongRadiusNozzleMeter(), false},
		{NewVenturiNozzleMeter(), NewIsa1932NozzleMeter(), false},
		{NewOrificeMeter(TapsFlange), Meter{Kind: MeterOrifice, Taps: TapsFlange}, true},
		{NewIsa1932NozzleMeter(), Meter{Kind: MeterIsa1932Nozzle}, true},
		{NewLongRadiusNozzleMeter(), Meter{Kind: MeterLongRadiusNozzle}, true},
		{NewVenturiNozzleMeter(), Meter{Kind: MeterVenturiNozzle}, true},
	} {
		if (tc.a == tc.b) != tc.equal {
			t.Errorf("meter equality: %+v", tc)
		}
	}
}

func TestTapsString(t *testing.T) {
	for _, tc := range []struct {
		taps Taps
		want string
	}{
		{TapsCorner, "corner"},
		{TapsFlange, "flange"},
		{TapsDAndHalfD, "d_and_half_d"},
		{Taps(-1), "unknown"},
		{Taps(3), "unknown"},
	} {
		if got := tc.taps.String(); got != tc.want {
			t.Errorf("taps %d: %q, want %q", int(tc.taps), got, tc.want)
		}
	}
}
