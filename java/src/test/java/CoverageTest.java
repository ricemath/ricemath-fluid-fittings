import com.ricemath.fluidfittings.FluidFittings;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashSet;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Each function of the C header has a Java method or an entry in the exception list. */
public final class CoverageTest {
    private static final Set<String> EXCEPTIONS = Set.of("errorKind", "errorKindName");

    private CoverageTest() {
    }

    public static void main(String[] args) throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_fluidfittings.h"));
        String readme = Files.readString(Path.of("java/README.md"));
        Set<String> methods = new HashSet<>();
        for (Method m : FluidFittings.class.getMethods()) {
            methods.add(m.getName());
        }
        Matcher m = Pattern.compile("(?m)^(?:int32_t|const char \\*)\\s*rm_fluidfittings_(\\w+)\\(").matcher(header);
        int seen = 0;
        int failed = 0;
        while (m.find()) {
            if (m.group(1).endsWith("_ratio") || m.group(1).endsWith("_i64")) {
                continue; // the forms of this language come with its own task
            }
            String name = ReplayTest.camel(m.group(1).replaceAll("_f32$", ""));
            if (m.group(1).endsWith("_f32")
                    && (name.equals("entranceSharp") || name.equals("exitNormal"))) {
                name += "F32";
            }
            seen++;
            if (methods.contains(name)) {
                continue;
            }
            if (EXCEPTIONS.contains(name) && readme.contains("Not in this language:") && readme.contains(name)) {
                continue;
            }
            System.err.println("no Java method and no named reason: " + name);
            failed++;
        }
        if (seen < 70 || failed != 0) {
            System.err.println("CoverageTest: failed, " + seen + " header functions seen");
            System.exit(1);
        }
        System.out.println("CoverageTest: ok (" + seen + " header functions)");
    }
}
