package fluidfittings

import "testing"

func TestMeterCompare(t *testing.T) {
	if NewOrificeMeter(TapsFlange) != NewOrificeMeter(TapsFlange) ||
		NewOrificeMeter(TapsCorner) == NewOrificeMeter(TapsDAndHalfD) ||
		NewIsa1932NozzleMeter() == NewLongRadiusNozzleMeter() ||
		NewVenturiNozzleMeter() == NewIsa1932NozzleMeter() {
		t.Fatal("meter equality")
	}
	for _, tc := range []struct {
		got  Meter
		kind MeterKind
		taps Taps
	}{
		{NewOrificeMeter(TapsFlange), MeterOrifice, TapsFlange},
		{NewIsa1932NozzleMeter(), MeterIsa1932Nozzle, TapsCorner},
		{NewLongRadiusNozzleMeter(), MeterLongRadiusNozzle, TapsCorner},
		{NewVenturiNozzleMeter(), MeterVenturiNozzle, TapsCorner},
	} {
		if tc.got.Kind != tc.kind || tc.got.Taps != tc.taps {
			t.Errorf("constructor: %+v", tc)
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
