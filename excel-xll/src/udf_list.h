/* fn, Office.js id, scalar signature shape, help (SI unless stated). */
UDF(change_k_basis, CHANGE_K_BASIS, S3, "Refer a loss coefficient to a new diameter at the same flow and pressure loss. k1: dimensionless; d1,d2: common length unit.")
UDF(pressure_drop, PRESSURE_DROP, S3, "Compute pressure loss from a coefficient, density and reference velocity. k: dimensionless; rho: kg/m^3; v: m/s; result: Pa.")
UDF(k_from_pressure_drop, K_FROM_PRESSURE_DROP, S3, "Infer a loss coefficient from pressure loss, density and reference velocity. dp: Pa; rho: kg/m^3; v: m/s; result: dimensionless.")
UDF(bend_rounded, BEND_ROUNDED, S4, "Compute a smooth bend loss coefficient referred to the pipe velocity. d,rc: common length unit; angle: degrees; fd,result: dimensionless.")
