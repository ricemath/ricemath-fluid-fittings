"""Print the same lines as capi/examples/example.c, through the Python package."""

import sys

import pyrmathfluidfittings as ff

TAPS_FLANGE = 1
METER_ORIFICE_CORNER = 0


def main() -> None:
    """Write the example lines to standard output."""
    write = sys.stdout.write
    write(f"cv_to_k(10, 0.05) = {ff.cv_to_k(10.0, 0.05):.15g}\n")
    write(f"expansion_sudden(0.05, 0.1) = {ff.expansion_sudden(0.05, 0.1):.15g}\n")
    coefficient = ff.orifice_coefficient(0.1, 0.05, 1e5, TAPS_FLANGE)
    write(f"orifice_coefficient = {coefficient:.15g}\n")
    flow = ff.mass_flow(METER_ORIFICE_CORNER, 0.1, 0.05, 100.0, 998.0, 1e-3, 1.0)
    write(f"mass_flow = {flow:.15g} kg/s\n")
    pressure = ff.differential_pressure(METER_ORIFICE_CORNER, 0.1, 0.05, flow, 998.0, 1e-3, 1.0)
    write(f"differential_pressure = {pressure:.15g} Pa\n")
    write(f"cv_to_k_f32(10, 0.05) = {ff.cv_to_k_f32(10.0, 0.05):.6g}\n")
    try:
        ff.k_to_cv(-1.0, 0.1)
    except ff.FluidFittingsError as error:
        write(
            f"k_to_cv(-1, 0.1): code={error.status} kind={error.kind} "
            f"name={error.kind_name} argument={error.position}\n"
        )
        write(f"field={error.name} reason={error.reason}\n")


main()
