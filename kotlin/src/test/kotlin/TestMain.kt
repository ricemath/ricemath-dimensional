import com.ricemath.dimensional.kotlin.Dimension
import com.ricemath.dimensional.kotlin.DimensionalException
import com.ricemath.dimensional.kotlin.Rational
import com.ricemath.dimensional.kotlin.catalog
import com.ricemath.dimensional.kotlin.defaultRepeating
import com.ricemath.dimensional.kotlin.find
import com.ricemath.dimensional.kotlin.formatDimension
import com.ricemath.dimensional.kotlin.measured
import com.ricemath.dimensional.kotlin.nullspaceBasis
import com.ricemath.dimensional.kotlin.parseDimension
import com.ricemath.dimensional.kotlin.piGroups
import com.ricemath.dimensional.kotlin.productDimension
import com.ricemath.dimensional.kotlin.rank
import com.ricemath.dimensional.kotlin.rationalNew
import com.ricemath.dimensional.kotlin.reynolds
import java.io.File
import java.lang.reflect.InvocationTargetException

private const val WRAPPER = "com.ricemath.dimensional.kotlin.FunctionsKt"
private const val PREFIX = "rm_dimensional_"

private fun check(condition: Boolean, message: String) {
    if (!condition) throw AssertionError(message)
}

private fun camel(snake: String): String {
    val parts = snake.split("_")
    return parts[0] + parts.drop(1).joinToString("") { it.replaceFirstChar { c -> c.uppercase() } }
}

private fun read(root: String, path: String): String = File(root, path).readText()

private fun wrapperText(root: String) =
    read(root, "kotlin/src/main/kotlin/com/ricemath/dimensional/kotlin/Functions.kt")

/** The names of the wrapper functions, each with the text of its parameter list. */
private fun wrapperForms(root: String): Map<String, List<String>> {
    val forms = mutableMapOf<String, MutableList<String>>()
    for (m in Regex("(?m)^fun (\\w+)\\(([^\n]*)\\): ").findAll(wrapperText(root))) {
        forms.getOrPut(m.groupValues[1]) { mutableListOf() }.add(m.groupValues[2])
    }
    return forms
}

private fun headerNames(root: String): List<String> {
    val pattern = Regex("(?m)^[a-z_0-9 ]*?[ *]($PREFIX\\w+)\\(")
    val files = listOf("ricemath_dimensional.h", "ricemath_dimensional_uncertain.h")
    return files.flatMap { f -> pattern.findAll(read(root, "capi/include/$f")).map { it.groupValues[1] } }
}

private fun hasCall(bare: String, forms: Map<String, List<String>>): Boolean {
    fun has(name: String, word: String?) =
        forms[name]?.any { word == null || it.contains(word) } ?: false
    return when {
        bare.endsWith("_f32_u") -> false
        bare.endsWith("_u") -> has(camel(bare.removeSuffix("_u")), "Measured")
        bare.endsWith("_f32") -> has(camel(bare.removeSuffix("_f32")), "Float")
        else -> has(camel(bare), null)
    }
}

/** Given each function of the C headers, then it has a Kotlin call or a line with a reason. */
private fun coverage(root: String) {
    val names = headerNames(root)
    check(names.isNotEmpty(), "no function name was found in the C headers")
    val reasons = read(root, "kotlin/not-in-this-package.tsv").lines().filter { it.isNotBlank() }
        .associate { it.substringBefore('\t') to it.substringAfter('\t') }
    val forms = wrapperForms(root)
    val missing = names.filter { !hasCall(it.removePrefix(PREFIX), forms) && it !in reasons }
    check(missing.isEmpty(), "no Kotlin call and no line in not-in-this-package.tsv for: $missing")
    val stale = reasons.keys.filter { it !in names }
    check(stale.isEmpty(), "not-in-this-package.tsv names a function that is not in the headers: $stale")
    val lying = reasons.keys.filter { hasCall(it.removePrefix(PREFIX), forms) }
    check(lying.isEmpty(), "not-in-this-package.tsv names a function that has a Kotlin call: $lying")
    println("coverage: ${names.size - reasons.size} functions have a Kotlin call, ${reasons.size} have a reason")
}

// ---- replay ----

private val failures = mutableListOf<String>()
private val replayed = mutableSetOf<String>()
private var rows = 0
private var skipped = 0

private fun fail(file: String, function: String, args: String, why: String) {
    if (failures.size < 20) failures.add("$file $function($args): $why")
}

private fun number(text: String): Double = when (text.lowercase()) {
    "nan" -> Double.NaN
    "inf", "+inf", "infinity" -> Double.POSITIVE_INFINITY
    "-inf", "-infinity" -> Double.NEGATIVE_INFINITY
    else -> text.toDouble()
}

private fun errorName(x: DimensionalException): String =
    if (x.kind() == DimensionalException.Kind.NO_VALUE) "NoValue" else "InvalidInput:${x.field()}"

private fun dataLines(root: String, file: String): List<List<String>> =
    read(root, "tests/fixtures/$file").lines()
        .filter { it.isNotBlank() && !it.startsWith("#") && !it.startsWith("function\t") }
        .map { it.split("\t") }

private fun withinBound(c: List<String>, y: Double, single: Boolean): Boolean {
    val o = c[3].toDouble()
    val eps = if (single) Math.scalb(1.0, -23) else Math.scalb(1.0, -52)
    val tiny = if (single) java.lang.Float.MIN_NORMAL.toDouble() else java.lang.Double.MIN_NORMAL
    return Math.abs(y - o) <= c[5].toDouble() * (eps * c[4].toDouble() + tiny)
}

private fun floats(root: String, file: String, single: Boolean) {
    val wrapper = Class.forName(WRAPPER)
    for (c in dataLines(root, file)) {
        val a = c[1].split(",")
        val type = if (single) Float::class.javaPrimitiveType!! else Double::class.javaPrimitiveType!!
        val values = a.map { if (single) number(it).toFloat() as Any else number(it) as Any }
        val m = wrapper.getMethod(camel(c[0]), *Array(a.size) { type })
        replayed.add(camel(c[0]))
        rows++
        try {
            val y = (m.invoke(null, *values.toTypedArray()) as Number).toDouble()
            if (c[2] != "-") fail(file, c[0], c[1], "expected error ${c[2]}")
            else if (!withinBound(c, y, single)) fail(file, c[0], c[1], "value $y differs from ${c[3]}")
        } catch (e: InvocationTargetException) {
            val x = e.cause as? DimensionalException ?: throw e
            if (errorName(x) != c[2]) fail(file, c[0], c[1], "error ${errorName(x)} but the file has ${c[2]}")
        }
    }
}

private fun variables(p: List<String>, n: Int) = Array(n) { i ->
    Dimension(IntArray(7) { k -> p[1 + 7 * i + k].toInt() })
}

private fun plain(d: Dimension) = d.toString().replace("[", "").replace("]", "").replace(" ", "")

private fun run(function: String, text: String): String {
    val p = text.split(",")
    return when (function) {
        "rank" -> rank(variables(p, p[0].toInt())).toString()
        "product_dimension" -> {
            val n = p[0].toInt()
            plain(productDimension(variables(p, n), LongArray(p.size - 1 - 7 * n) { p[1 + 7 * n + it].toLong() }))
        }
        "nullspace_basis" -> {
            val rowsOut = nullspaceBasis(variables(p, p[0].toInt()))
            (listOf(rowsOut.size.toString()) + rowsOut.map { it.joinToString(",") }).joinToString(",")
        }
        "default_repeating" -> {
            val r = defaultRepeating(variables(p, p[0].toInt()))
            (listOf(r.size.toString()) + r.map { it.toString() }).joinToString(",")
        }
        "pi_groups" -> {
            val n = p[0].toInt()
            val count = p[1 + 7 * n].toInt()
            val g = piGroups(variables(p, n), IntArray(count) { p[2 + 7 * n + it].toInt() })
            (listOf(g.size.toString()) + g.flatMap { row -> row.map { it.toString() } }).joinToString(",")
        }
        "format_dimension" -> formatDimension(Dimension(IntArray(7) { p[it].toInt() }))
        "parse_dimension" -> plain(parseDimension(text))
        "find" -> find(text).function()
        "catalog" -> {
            val n = catalog(text.toInt())
            val f = n.factors().joinToString(";") { "${it.name()}:${it.exponent()}:${plain(it.dimension())}" }
            "${n.symbol()}|${n.name()}|${n.function()}|${n.definition()}|${n.denominator()}|$f"
        }
        else -> throw IllegalStateException("unknown function $function")
    }
}

private fun exact(root: String) {
    for (c in dataLines(root, "exact.tsv")) {
        if (c[2] == "InvalidInput:out" || c[2] == "InvalidInput:buf") {
            skipped++ // the binding sizes the output itself
            continue
        }
        rows++
        replayed.add(camel(c[0]))
        try {
            val got = run(c[0], c[1])
            if (c[2] != "-") fail("exact.tsv", c[0], c[1], "expected error ${c[2]}")
            else if (got != c[3]) fail("exact.tsv", c[0], c[1], "got $got but the file has ${c[3]}")
        } catch (x: DimensionalException) {
            if (errorName(x) != c[2]) fail("exact.tsv", c[0], c[1], "error ${errorName(x)} but the file has ${c[2]}")
        }
    }
}

/** Given the replay data of the Java tests, then each result agrees at the tolerance of the Java test. */
private fun replay(root: String) {
    floats(root, "values.tsv", false)
    floats(root, "values_f32.tsv", true)
    exact(root)
    check(failures.isEmpty(), failures.joinToString("\n"))
    check(rows > 1000, "too few rows replayed: $rows")
    for ((name, forms) in wrapperForms(root).toSortedMap()) {
        if (name in replayed) continue
        val reason = if (name.endsWith("Propagate") || forms.any { it.contains("Measured") }) {
            "the replay files hold plain calls only"
        } else {
            "the replay files have no rows for it"
        }
        println("no replay data: $name ($reason)")
    }
    println("replay: $rows rows agree, $skipped buffer-size rows skipped")
}

// ---- errors ----

private inline fun mustThrow(what: String, body: () -> Unit): DimensionalException {
    try {
        body()
    } catch (e: DimensionalException) {
        return e
    }
    throw AssertionError("$what must throw")
}

/** Given inputs that break a rule, then the call throws DimensionalException with kind, field and reason. */
private fun errors() {
    val e = mustThrow("a negative density") { reynolds(-1.0, 1.5, 0.05, 0.001002) }
    check(e.kind() == DimensionalException.Kind.INVALID_INPUT, "kind")
    check(e.field() == "rho", "field")
    check(e.parameter() == 0, "parameter position")
    check(e.reason().isNotEmpty() && e.message!!.contains("rho"), "reason and message")
    val nan = mustThrow("NaN") { reynolds(Double.NaN, 1.5, 0.05, 0.001002) }
    check(nan.kind() == DimensionalException.Kind.INVALID_INPUT, "NaN kind")
    val big = mustThrow("overflow") { reynolds(Double.MAX_VALUE, Double.MAX_VALUE, Double.MAX_VALUE, Double.MIN_VALUE) }
    check(big.kind() == DimensionalException.Kind.NO_VALUE, "overflow kind")
    check(mustThrow("empty variables") { rank(emptyArray()) }.field() == "vars", "empty variables field")
    mustThrow("zero denominator") { rationalNew(1, 0) }
    check(mustThrow("bad text") { parseDimension("not a dimension ^^") }.field() == "text", "bad text field")
    check(parseDimension("M") == Dimension.of(1, 0, 0, 0, 0, 0, 0), "the process goes on after an error")
    check(rationalNew(2, 4) == Rational(1, 2), "a fraction is reduced")
    val plainValue = reynolds(998.2, 1.5, 0.05, 0.001002)
    val m = reynolds(measured(998.2), measured(1.5, 0.03), measured(0.05), measured(0.001002))
    check(m.value == plainValue && m.isAvailable, "the measured call has the bits of the plain call")
    check(m.stdDev!! > 0.0 && m.gradient!!.size == 4 && m.reason == null, "stdDev and gradient")
    println("errors: all checks passed")
}

// ---- page ----

/** Given the page, then it is written, has a table row for each function and names each missing one. */
private fun page(root: String) {
    val text = read(root, "kotlin/README.md")
    check(!text.contains("<!-- package: in preparation -->"), "the page still says in preparation")
    check(text.contains("## Release notes"), "the page has no Release notes")
    check(text.contains("<!-- functions: begin") && text.contains("<!-- functions: end -->"), "no markers")
    val noRow = wrapperForms(root).keys.filter { !text.contains("| `$it` |") && !it.endsWith("Propagate") }
    check(noRow.isEmpty(), "no table row on the page for: $noRow")
    val reasons = read(root, "kotlin/not-in-this-package.tsv").lines().filter { it.isNotBlank() }
    val noLine = reasons.map { it.substringBefore('\t') }.filter { !text.contains("`$it`") }
    check(noLine.isEmpty(), "no line on the page for: $noLine")
    println("page: the table and the list of missing functions are complete")
}

fun main(args: Array<String>) {
    val root = if (args.size > 1) args[1] else "."
    when (args.firstOrNull()) {
        "coverage" -> coverage(root)
        "replay" -> replay(root)
        "errors" -> errors()
        "page" -> page(root)
        else -> throw IllegalArgumentException("the test name is coverage, replay, errors or page")
    }
}
