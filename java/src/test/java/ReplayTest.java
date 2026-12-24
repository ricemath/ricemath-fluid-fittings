import com.ricemath.fluidfittings.ErrorKind;
import com.ricemath.fluidfittings.FluidFittings;
import com.ricemath.fluidfittings.FluidFittingsException;
import com.ricemath.fluidfittings.Meter;
import com.ricemath.fluidfittings.Taps;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/** Replays the rows of the repository test tables through the Java methods. */
public final class ReplayTest {
    private ReplayTest() {
    }

    static double number(String s) {
        return switch (s) {
            case "nan" -> Double.NaN;
            case "inf", "+inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(s);
        };
    }

    static String camel(String n) {
        String[] p = n.split("_");
        StringBuilder b = new StringBuilder(p[0]);
        for (int i = 1; i < p.length; i++) {
            b.append(Character.toUpperCase(p[i].charAt(0))).append(p[i].substring(1));
        }
        return b.toString();
    }

    static Method find(String name, boolean single) {
        if (single && (name.equals("entranceSharp") || name.equals("exitNormal"))) {
            name += "F32";
        }
        for (Method m : FluidFittings.class.getMethods()) {
            if (m.getName().equals(name) && m.getReturnType() != com.ricemath.fluidfittings.MeasuredResult.class && (m.getReturnType() == float.class) == single) {
                return m;
            }
        }
        throw new IllegalStateException("no Java method " + name);
    }

    static Object[] convert(Method m, List<Double> args) {
        Class<?>[] types = m.getParameterTypes();
        if (types.length != args.size()) {
            throw new IllegalStateException(m.getName() + ": " + types.length + " parameters, "
                    + args.size() + " arguments");
        }
        Object[] out = new Object[types.length];
        for (int i = 0; i < types.length; i++) {
            double v = args.get(i);
            if (types[i] == Meter.class) {
                out[i] = Meter.values()[(int) v];
            } else if (types[i] == Taps.class) {
                out[i] = Taps.values()[(int) v];
            } else if (types[i] == float.class) {
                out[i] = (float) v;
            } else {
                out[i] = v;
            }
        }
        return out;
    }

    static int run(String file, boolean single, List<String> failures) throws Exception {
        List<String> lines = Files.readAllLines(Path.of(file));
        double eps = single ? Math.pow(2, -23) : Math.pow(2, -52);
        Map<String, double[]> last = new HashMap<>();
        int rows = 0;
        int errorRows = 0;
        for (String line : lines) {
            if (line.startsWith("#") || line.startsWith("function\t") || line.isEmpty()) {
                continue;
            }
            String[] f = line.split("\t", -1);
            Method m = find(camel(f[0]), single);
            List<Double> args = new ArrayList<>();
            for (int i = 1; i < 8; i++) {
                if (!f[i].equals("-")) {
                    args.add(number(f[i]));
                }
            }
            String at = file + " " + f[0] + args;
            rows++;
            double y;
            try {
                y = ((Number) m.invoke(null, convert(m, args))).doubleValue();
            } catch (InvocationTargetException e) {
                if (!f[8].equals("-") && e.getCause() instanceof FluidFittingsException x) {
                    errorRows++;
                    boolean ok = f[8].equals("NoValue") ? x.kind() == ErrorKind.NO_VALUE
                            : x.kind() == ErrorKind.INVALID_INPUT && f[8].equals("InvalidInput:" + x.field());
                    if (!ok) {
                        failures.add(at + ": expected " + f[8] + ", got " + x.getMessage());
                    }
                } else {
                    failures.add(at + ": unexpected " + e.getCause());
                }
                continue;
            }
            if (!f[8].equals("-")) {
                failures.add(at + ": expected " + f[8] + ", got " + y);
                continue;
            }
            double o = number(f[9]);
            double bound = number(f[11]) * eps * number(f[10]);
            if (!(Math.abs(y - o) <= bound)) {
                failures.add(at + ": got " + y + ", oracle " + o + ", bound " + bound);
            }
            if (!f[12].equals("-")) {
                double x = number(f[12]);
                if (!(Math.abs(y - x) <= bound + Math.abs(x - o))) {
                    failures.add(at + ": got " + y + ", fluids " + x);
                }
            }
            if (!f[13].equals("-")) {
                double[] prev = last.get(f[14]);
                if (prev != null) {
                    double step = f[13].equals("up") ? y - prev[0] : prev[0] - y;
                    if (!(-step <= 2 * Math.max(bound, prev[1]))) {
                        failures.add(at + ": not " + f[13] + ": " + prev[0] + " then " + y);
                    }
                }
                last.put(f[14], new double[] {y, bound});
            }
        }
        if (rows < 1000 || errorRows < 100) {
            failures.add(file + ": too few rows: " + rows + ", " + errorRows);
        }
        return rows;
    }

    public static void main(String[] args) throws Exception {
        String dir = args.length > 0 ? args[0] : "tests/fixtures";
        List<String> failures = new ArrayList<>();
        int a = run(dir + "/values.tsv", false, failures);
        int b = run(dir + "/values_f32.tsv", true, failures);
        if (!failures.isEmpty()) {
            failures.stream().limit(20).forEach(System.err::println);
            System.err.println("ReplayTest: " + failures.size() + " failed rows");
            System.exit(1);
        }
        System.out.println("ReplayTest: ok (" + a + " f64 rows, " + b + " f32 rows)");
    }
}
