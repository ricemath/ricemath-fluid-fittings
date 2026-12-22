import com.ricemath.fluidfittings.FluidFittings;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.regex.Pattern;
import javax.xml.XMLConstants;
import javax.xml.parsers.DocumentBuilderFactory;
import javax.xml.xpath.XPathFactory;
import org.w3c.dom.Document;

/** Checks jar extraction, cleanup, platform diagnostics and Maven metadata without dependencies. */
public final class JarTest {
    private JarTest() {
    }

    private static void check(boolean condition, String message) {
        if (!condition) {
            throw new AssertionError(message);
        }
    }

    private static void child(boolean missing) throws Exception {
        check(FluidFittings.class.getProtectionDomain().getCodeSource().getLocation().getPath()
                .endsWith(".jar"), "binding did not come from a jar");
        check(System.getProperty("ricemath.fluid-fittings.lib") == null, "library property set");
        check(System.getenv("RICEMATH_FLUID_FITTINGS_LIB") == null, "library override set");
        check(System.getProperty("java.library.path").isEmpty(), "library path set");
        if (missing) {
            System.setProperty("os.name", "MissingOS");
            System.setProperty("os.arch", "MissingArch");
            try {
                FluidFittings.entranceSharp();
                throw new AssertionError("unsupported platform loaded a library");
            } catch (ExceptionInInitializerError e) {
                String message = String.valueOf(e.getCause());
                check(message.contains("missingos-missingarch"), message);
                check(message.contains("ricemath.fluid-fittings.lib"), message);
            }
        } else {
            check(Double.isFinite(FluidFittings.entranceSharp()), "jar call failed");
            Path root = Path.of(System.getProperty("java.io.tmpdir"));
            try (var entries = Files.list(root)) {
                List<Path> dirs = entries.toList();
                check(dirs.size() == 1 && Files.isDirectory(dirs.getFirst()), "no private directory");
                if (Files.getFileStore(root).supportsFileAttributeView("posix")) {
                    var permissions = Files.getPosixFilePermissions(dirs.getFirst());
                    check(permissions.stream().noneMatch(p -> p.name().startsWith("GROUP_")
                            || p.name().startsWith("OTHERS_")), "directory is not private");
                }
            }
        }
    }

    // Given a jar and no overrides, when a child loads it, then extraction is private and cleaned up.
    private static void runChild(boolean missing) throws Exception {
        Path temp = Files.createTempDirectory("jar-test-");
        try {
            var process = new ProcessBuilder(Path.of(System.getProperty("java.home"), "bin", "java").toString(),
                    "--enable-native-access=ALL-UNNAMED", "-Djava.library.path=",
                    "-Djava.io.tmpdir=" + temp, "-cp", System.getProperty("java.class.path"),
                    "JarTest", missing ? "missing" : "load");
            for (String variable : List.of("RICEMATH_FLUID_FITTINGS_LIB", "JAVA_TOOL_OPTIONS",
                    "JDK_JAVA_OPTIONS", "_JAVA_OPTIONS", "LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH")) {
                process.environment().remove(variable);
            }
            Process running = process.inheritIO().start();
            if (!running.waitFor(15, TimeUnit.SECONDS)) {
                running.destroyForcibly();
                throw new AssertionError("loader child timed out");
            }
            check(running.exitValue() == 0, "loader child failed");
            try (var entries = Files.list(temp)) {
                check(entries.findAny().isEmpty(), "extracted library or directory left after exit");
            }
        } finally {
            Files.delete(temp);
        }
    }

    // Given the POM, when parsed offline, then Central metadata and the Cargo version agree.
    private static void pom() throws Exception {
        var factory = DocumentBuilderFactory.newInstance();
        factory.setFeature(XMLConstants.FEATURE_SECURE_PROCESSING, true);
        factory.setFeature("http://apache.org/xml/features/disallow-doctype-decl", true);
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_DTD, "");
        factory.setAttribute(XMLConstants.ACCESS_EXTERNAL_SCHEMA, "");
        Document document = factory.newDocumentBuilder().parse("java/pom.xml");
        var xpath = XPathFactory.newInstance().newXPath();
        var version = Pattern.compile("(?m)^version = \"([^\"]+)\"")
                .matcher(Files.readString(Path.of("Cargo.toml")));
        check(version.find(), "Cargo version missing");
        for (var expected : List.of(
                List.of("groupId", "com.ricemath"), List.of("artifactId", "ricemath-fluid-fittings"),
                List.of("version", version.group(1)), List.of("url", "https://ricemath.com"))) {
            check(xpath.evaluate("/project/" + expected.get(0), document).equals(expected.get(1)),
                    "POM " + expected.get(0));
        }
        for (String field : List.of("name", "description", "developers/developer/name", "scm/url",
                "scm/connection", "scm/developerConnection")) {
            check(!xpath.evaluate("/project/" + field, document).isBlank(), "POM missing " + field);
        }
        for (String license : List.of("MIT", "Apache-2.0")) {
            check(!xpath.evaluate("/project/licenses/license[name='" + license + "']/url", document)
                    .isBlank(), "POM missing license " + license);
        }
        check(xpath.evaluate("count(//dependency)", document).equals("0"), "POM has dependencies");
        for (String plugin : List.of("maven-source-plugin", "maven-javadoc-plugin")) {
            check(!xpath.evaluate("//plugin[artifactId='" + plugin + "']/executions/execution/goals/goal",
                    document).isBlank(), "POM missing " + plugin);
        }
        System.out.println("JarTest: POM metadata and Cargo version PASS");
    }

    public static void main(String[] args) throws Exception {
        if (args.length != 0) {
            child(args[0].equals("missing"));
            return;
        }
        pom();
        runChild(false);
        runChild(true);
        System.out.println("JarTest: bundled load, private extraction, cleanup, missing platform PASS");
    }
}
