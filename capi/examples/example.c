#include "ricemath_fluidfittings.h"
#include <stdio.h>

int main(void) {
    double out = 0.0;
    double flow = 0.0;
    float outf = 0.0f;
    int32_t code;
    rm_fluidfittings_error_detail d;
    code = rm_fluidfittings_cv_to_k(10.0, 0.05, &out, NULL);
    if (code == 0) { printf("cv_to_k(10, 0.05) = %.15g\n", out); }
    code = rm_fluidfittings_expansion_sudden(0.05, 0.1, &out, NULL);
    if (code == 0) { printf("expansion_sudden(0.05, 0.1) = %.15g\n", out); }
    code = rm_fluidfittings_orifice_coefficient(0.1, 0.05, 1e5, RM_FLUIDFITTINGS_TAPS_FLANGE, &out, NULL);
    if (code == 0) { printf("orifice_coefficient = %.15g\n", out); }
    code = rm_fluidfittings_mass_flow(RM_FLUIDFITTINGS_METER_ORIFICE_CORNER, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.0, &flow, NULL);
    if (code == 0) { printf("mass_flow = %.15g kg/s\n", flow); }
    code = rm_fluidfittings_differential_pressure(RM_FLUIDFITTINGS_METER_ORIFICE_CORNER, 0.1, 0.05, flow, 998.0, 1e-3, 1.0, &out, NULL);
    if (code == 0) { printf("differential_pressure = %.15g Pa\n", out); }
    code = rm_fluidfittings_cv_to_k_f32(10.0f, 0.05f, &outf, NULL);
    if (code == 0) { printf("cv_to_k_f32(10, 0.05) = %.6g\n", (double)outf); }
    code = rm_fluidfittings_k_to_cv(-1.0, 0.1, &out, &d);
    printf("k_to_cv(-1, 0.1): code=%d kind=%d name=%s argument=%d\n", code,
           rm_fluidfittings_error_kind(code), rm_fluidfittings_error_kind_name(code), code / 256 - 1);
    printf("field=%s reason=%s\n", d.field, d.reason);
    return 0;
}
