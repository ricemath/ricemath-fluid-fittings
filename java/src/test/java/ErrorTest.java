import com.ricemath.fluidfittings.ErrorKind;
import com.ricemath.fluidfittings.FluidFittings;
import com.ricemath.fluidfittings.FluidFittingsException;
import com.ricemath.fluidfittings.Meter;

/** Input that the C library rejects gives an exception; the process goes on. */
public final class ErrorTest {
    private ErrorTest() {
    }

    static void check(boolean ok, String what) {
        if (!ok) {
            System.err.println("ErrorTest: failed: " + what);
            System.exit(1);
        }
    }

    public static void main(String[] args) {
        try {
            FluidFittings.cvToK(-1.0, 0.05);
            check(false, "no exception for cv = -1");
        } catch (FluidFittingsException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
            check(e.field().equals("cv"), "field " + e.field());
            check(e.argumentPosition() == 0, "position " + e.argumentPosition());
            check(!e.reason().isEmpty(), "reason");
            check(e.getMessage().contains("cv"), "message " + e.getMessage());
        }
        try {
            FluidFittings.contractionSudden(0.1f, 0.2f);
            check(false, "no exception for d2 > d1 (float)");
        } catch (FluidFittingsException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "float kind " + e.kind());
            check(e.argumentPosition() == 1, "float position " + e.argumentPosition());
        }
        try {
            FluidFittings.massFlow(Meter.ORIFICE_CORNER_TAPS, 0.1, 0.05, -5.0, 1000.0, 0.001, 1.0);
            check(false, "no exception for dp < 0");
        } catch (FluidFittingsException e) {
            check(e.field().equals("dp"), "mass flow field " + e.field());
        }
        check(FluidFittings.cvToK(1.0, 0.05) > 0.86, "the process still works");
        check(!FluidFittings.version().isEmpty(), "version");
        System.out.println("ErrorTest: ok");
    }
}
