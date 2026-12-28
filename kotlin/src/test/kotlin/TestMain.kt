import com.ricemath.fluidfittings.kotlin.ErrorKind
import com.ricemath.fluidfittings.kotlin.FluidFittings
import com.ricemath.fluidfittings.kotlin.FluidFittingsException
import com.ricemath.fluidfittings.kotlin.Measured
import com.ricemath.fluidfittings.kotlin.MeasuredResult
import com.ricemath.fluidfittings.kotlin.Meter
import com.ricemath.fluidfittings.kotlin.Taps
import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path

private val WRAPPERS = "kotlin/src/main/kotlin/com/ricemath/fluidfittings/kotlin"
private val HEADERS = listOf(
    "capi/include/ricemath_fluid_fittings_uncertain.h",
    "capi/include/ricemath_fluidfittings.h",
)

private fun fail(message: String): Nothing = throw IllegalStateException(message)

private fun camel(name: String): String {
    val parts = name.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar { c -> c.uppercase() } }
}

/** Gives the Kotlin names that count as a call of a C function; empty when none can. */
private fun kotlinNames(cName: String): List<String> {
    val base = cName.removePrefix("rm_fluid_fittings_").removePrefix("rm_fluidfittings_")
    return when {
        base.endsWith("_f32_u") || base == "note_text" -> emptyList()
        base.endsWith("_u") -> listOf(camel(base.removeSuffix("_u")))
        base.endsWith("_propagate") -> listOf(camel(base))
        base.endsWith("_f32") -> {
            val name = camel(base.removeSuffix("_f32"))
            listOf(if (name == "entranceSharp" || name == "exitNormal") name + "F32" else name)
        }
        else -> listOf(camel(base))
    }
}

private fun coverage() {
    val wrapper = Files.list(Path.of(WRAPPERS)).use { files ->
        files.filter { it.toString().endsWith(".kt") }.toList().joinToString("\n") { Files.readString(it) }
    }
    val reasons = Files.readAllLines(Path.of("kotlin/not-in-this-package.tsv"))
        .filter { it.isNotBlank() }
        .associate { line ->
            val cells = line.split("\t")
            if (cells.size != 2 || cells[1].isBlank()) fail("tsv line has no reason: $line")
            cells[0] to cells[1]
        }
    val pattern = Regex("(?m)^(?:int32_t|const char \\*)\\s*(rm_fluid_?fittings_\\w+)\\(")
    val names = HEADERS.flatMap { pattern.findAll(Files.readString(Path.of(it))).map { m -> m.groupValues[1] } }.toSet()
    if (names.isEmpty()) fail("coverage: no function found in the C headers")
    val missing = names.sorted().filter { name ->
        name !in reasons && kotlinNames(name).none { wrapper.contains("fun $it(") }
    }
    missing.forEach { System.err.println("no Kotlin call and no line in not-in-this-package.tsv: $it") }
    if (missing.isNotEmpty()) fail("coverage: ${missing.size} functions without a call: ${missing.first()}")
    println("coverage: ok (${names.size} header functions, ${reasons.size} with a reason)")
}

private fun number(s: String): Double = when (s) {
    "nan" -> Double.NaN
    "inf", "+inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    else -> s.toDouble()
}

private fun findMethod(name: String, single: Boolean): Method {
    val wanted = if (single && (name == "entranceSharp" || name == "exitNormal")) name + "F32" else name
    val primitive = if (single) Float::class.javaPrimitiveType else Double::class.javaPrimitiveType
    return FluidFittings::class.java.methods.firstOrNull { it.name == wanted && it.returnType == primitive }
        ?: fail("no Kotlin call $wanted")
}

private fun convert(m: Method, args: List<Double>): Array<Any> {
    if (m.parameterCount != args.size) fail("${m.name}: ${m.parameterCount} parameters, ${args.size} arguments")
    return Array(args.size) { i ->
        val v = args[i]
        when (m.parameterTypes[i]) {
            Meter::class.java -> Meter.entries[v.toInt()]
            Taps::class.java -> Taps.entries[v.toInt()]
            Float::class.javaPrimitiveType -> v.toFloat()
            else -> v
        }
    }
}

private fun withdrawnNames(whole: MutableSet<String>, byMeter: MutableSet<String>) {
    for (line in Files.readAllLines(Path.of("docs/withdrawn.txt"))) {
        val name = line.split("\t")[0]
        if (name.contains("[")) byMeter.add(name.substringBefore("[")) else if (name.isNotEmpty()) whole.add(name)
    }
}

private fun replayFile(file: String, single: Boolean, failures: MutableList<String>, seen: MutableSet<String>): Int {
    val whole = HashSet<String>()
    val byMeter = HashSet<String>()
    withdrawnNames(whole, byMeter)
    val eps = if (single) Math.pow(2.0, -23.0) else Math.pow(2.0, -52.0)
    val last = HashMap<String, DoubleArray>()
    var rows = 0
    var errorRows = 0
    for (line in Files.readAllLines(Path.of(file))) {
        if (line.startsWith("#") || line.startsWith("function\t") || line.isEmpty()) continue
        val f = line.split("\t")
        val args = (1 until 8).filter { f[it] != "-" }.map { number(f[it]) }
        val gone = f[0] in whole || (f[0] in byMeter && args.isNotEmpty() && args[0] in listOf(3.0, 4.0, 5.0))
        if (gone) continue
        val name = camel(f[0])
        val m = findMethod(name, single)
        seen.add(name)
        val at = "$file ${f[0]}$args"
        rows++
        val y: Double
        try {
            y = (m.invoke(FluidFittings, *convert(m, args)) as Number).toDouble()
        } catch (e: InvocationTargetException) {
            val x = e.cause
            if (f[8] != "-" && x is FluidFittingsException) {
                errorRows++
                val ok = if (f[8] == "NoValue") x.kind() == ErrorKind.NO_VALUE
                else x.kind() == ErrorKind.INVALID_INPUT && f[8] == "InvalidInput:" + x.field()
                if (!ok) failures.add("$at: expected ${f[8]}, got ${x.message}")
            } else {
                failures.add("$at: unexpected $x")
            }
            continue
        }
        if (f[8] != "-") {
            failures.add("$at: expected ${f[8]}, got $y")
            continue
        }
        val o = number(f[9])
        val bound = number(f[11]) * eps * number(f[10])
        if (!(Math.abs(y - o) <= bound)) failures.add("$at: got $y, oracle $o, bound $bound")
        if (f[12] != "-") {
            val x = number(f[12])
            if (!(Math.abs(y - x) <= bound + Math.abs(x - o))) failures.add("$at: got $y, fluids $x")
        }
        if (f[13] != "-") {
            val prev = last[f[14]]
            if (prev != null) {
                val step = if (f[13] == "up") y - prev[0] else prev[0] - y
                if (!(-step <= 2 * Math.max(bound, prev[1]))) failures.add("$at: not ${f[13]}: ${prev[0]} then $y")
            }
            last[f[14]] = doubleArrayOf(y, bound)
        }
    }
    if (rows < 1000 || errorRows < 100) failures.add("$file: too few rows: $rows, $errorRows")
    return rows
}

private fun replay() {
    val failures = ArrayList<String>()
    val seen = HashSet<String>()
    val a = replayFile("tests/fixtures/values.tsv", false, failures, seen)
    val b = replayFile("tests/fixtures/values_f32.tsv", true, failures, seen)
    val names = FluidFittings::class.java.methods
        .filter { it.returnType == Double::class.javaPrimitiveType && it.declaringClass == FluidFittings::class.java }
        .map { it.name }.filter { !it.contains('$') }.toSortedSet()
    names.filter { it !in seen }.forEach { println("replay: no replay data for $it: the value tables have no row for it") }
    if (failures.isNotEmpty()) {
        failures.take(20).forEach { System.err.println(it) }
        fail("replay: ${failures.size} failed rows")
    }
    println("replay: ok ($a f64 rows, $b f32 rows)")
}

private fun expectError(field: String, kind: ErrorKind, block: () -> Any?) {
    try {
        block().let { }
    } catch (e: FluidFittingsException) {
        if (e.kind() != kind || e.field() != field) fail("wrong error: ${e.kind()} ${e.field()} ${e.message}")
        return
    }
    fail("no error for $field")
}

private fun errors() {
    try {
        FluidFittings.contractionSudden(d1 = -0.1, d2 = 0.05)
        fail("no error")
    } catch (e: FluidFittingsException) {
        if (e.kind() != ErrorKind.INVALID_INPUT || e.field() != "d1") fail("wrong error: ${e.message}")
        if (e.reason() != "must be finite and greater than 0") fail("wrong reason: ${e.reason()}")
        if (e.argumentPosition() != 0) fail("wrong position: ${e.argumentPosition()}")
    }
    expectError("std_dev", ErrorKind.INVALID_INPUT) { FluidFittings.cvToKv(Measured(10.0, -1.0)) }
    expectError("angle", ErrorKind.INVALID_INPUT) { FluidFittings.entranceAngled(Measured(-1.0, 0.1)) }
    val plain = FluidFittings.cvToK(cv = 10.0, d = 0.05)
    val result: MeasuredResult = FluidFittings.cvToK(cv = Measured.exact(10.0), d = Measured.exact(0.05))
    if (!result.available || result.value != plain || result.stdDev != 0.0) fail("exact input changed the value")
    if (result.gradients.size != 2 || result.inputNames.size != 2) fail("wrong gradient count")
    println("errors: ok")
}

private fun page() {
    val page = Files.readString(Path.of("kotlin/README.md"))
    if (page.contains("package: in preparation")) fail("page: the page says in preparation")
    for (heading in listOf("## Install", "## Quick start", "## Errors", "## Functions", "## Release notes")) {
        if (!page.contains(heading)) fail("page: no $heading")
    }
    val source = Files.readString(Path.of("$WRAPPERS/FluidFittings.kt"))
    val names = Regex("fun (\\w+)\\([^\\n]*\\): Double =").findAll(source).map { it.groupValues[1] }.toSet()
    if (names.isEmpty()) fail("page: no function in the wrapper")
    val missing = names.filter { !page.contains("| `$it` ") }
    if (missing.isNotEmpty()) fail("page: no table line for ${missing.joinToString()}")
    println("page: ok (${names.size} table lines)")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> fail("usage: TestMain coverage|replay|errors|page")
    }
}
