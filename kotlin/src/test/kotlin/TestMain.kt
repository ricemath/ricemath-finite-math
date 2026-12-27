package com.ricemath.finitemath.kotlin

import com.ricemath.finitemath.ErrorKind
import com.ricemath.finitemath.FiniteMathException
import com.ricemath.finitemath.Measured
import com.ricemath.finitemath.Period
import com.ricemath.finitemath.PeriodF32
import com.ricemath.finitemath.When
import java.io.File
import java.util.Locale
import kotlin.math.abs

/** Tests of the Kotlin package. Run from the repository root: `TestMainKt coverage|replay|errors|page`. */

private const val WRAPPER_DIR = "kotlin/src/main/kotlin/com/ricemath/finitemath/kotlin"
private val HEADERS = listOf("capi/include/ricemath_finite_math.h", "capi/include/ricemath_finite_math_uncertain.h")

private class TestFailure(message: String) : RuntimeException(message)

private fun fail(message: String): Nothing = throw TestFailure(message)

private fun check(ok: Boolean, what: String) {
    if (!ok) fail("FAILED: $what")
}

private fun sl(a: DoubleArray, from: Int, len: Int): DoubleArray =
    a.copyOfRange(minOf(from, a.size), minOf(from + len, a.size))

private fun fl(a: DoubleArray): FloatArray = FloatArray(a.size) { a[it].toFloat() }

private fun wrap(v: Double) = doubleArrayOf(v)
private fun wrap(v: Float) = doubleArrayOf(v.toDouble())
private fun wrap(v: Boolean) = doubleArrayOf(if (v) 1.0 else 0.0)
private fun wrap(v: DoubleArray) = v
private fun wrap(v: FloatArray) = DoubleArray(v.size) { v[it].toDouble() }

private fun rec(p: Array<Period>, number: Int): DoubleArray =
    p[number - 1].let { doubleArrayOf(it.payment, it.interest, it.principal, it.balance) }

private fun rec(p: Array<PeriodF32>, number: Int): DoubleArray =
    p[number - 1].let { doubleArrayOf(it.payment.toDouble(), it.interest.toDouble(), it.principal.toDouble(), it.balance.toDouble()) }

private fun number(text: String): Double = when (text.lowercase(Locale.ROOT)) {
    "nan" -> Double.NaN
    "inf", "+inf", "infinity" -> Double.POSITIVE_INFINITY
    "-inf", "-infinity" -> Double.NEGATIVE_INFINITY
    else -> text.toDouble()
}

private fun list(text: String): DoubleArray =
    if (text == "-") DoubleArray(0) else text.split(",").map { number(it) }.toDoubleArray()

private fun dispatch(key: String, a: DoubleArray, w: When): DoubleArray = when (key) {
        "f64:fv" -> wrap(FiniteMath.fv(a[0], a[1], a[2], a[3], w))
        "f32:fv" -> wrap(FiniteMath.fv(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat(), w))
        "f64:pv" -> wrap(FiniteMath.pv(a[0], a[1], a[2], a[3], w))
        "f32:pv" -> wrap(FiniteMath.pv(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat(), w))
        "f64:pmt" -> wrap(FiniteMath.pmt(a[0], a[1], a[2], a[3], w))
        "f32:pmt" -> wrap(FiniteMath.pmt(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat(), w))
        "f64:nper" -> wrap(FiniteMath.nper(a[0], a[1], a[2], a[3], w))
        "f32:nper" -> wrap(FiniteMath.nper(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat(), w))
        "f64:rate" -> wrap(FiniteMath.rate(a[0], a[1], a[2], a[3], w))
        "f32:rate" -> wrap(FiniteMath.rate(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat(), w))
        "f64:ipmt" -> wrap(FiniteMath.ipmt(a[0], a[1].toLong(), a[2], a[3], a[4], w))
        "f32:ipmt" -> wrap(FiniteMath.ipmt(a[0].toFloat(), a[1].toLong(), a[2].toFloat(), a[3].toFloat(), a[4].toFloat(), w))
        "f64:ppmt" -> wrap(FiniteMath.ppmt(a[0], a[1].toLong(), a[2], a[3], a[4], w))
        "f32:ppmt" -> wrap(FiniteMath.ppmt(a[0].toFloat(), a[1].toLong(), a[2].toFloat(), a[3].toFloat(), a[4].toFloat(), w))
        "f64:simple_interest" -> wrap(FiniteMath.simpleInterest(a[0], a[1], a[2]))
        "f32:simple_interest" -> wrap(FiniteMath.simpleInterest(a[0].toFloat(), a[1].toFloat(), a[2].toFloat()))
        "f64:compound_amount" -> wrap(FiniteMath.compoundAmount(a[0], a[1], a[2].toLong(), a[3]))
        "f32:compound_amount" -> wrap(FiniteMath.compoundAmount(a[0].toFloat(), a[1].toFloat(), a[2].toLong(), a[3].toFloat()))
        "f64:continuous_amount" -> wrap(FiniteMath.continuousAmount(a[0], a[1], a[2]))
        "f32:continuous_amount" -> wrap(FiniteMath.continuousAmount(a[0].toFloat(), a[1].toFloat(), a[2].toFloat()))
        "f64:effective_rate" -> wrap(FiniteMath.effectiveRate(a[0], a[1].toLong()))
        "f32:effective_rate" -> wrap(FiniteMath.effectiveRate(a[0].toFloat(), a[1].toLong()))
        "f64:nominal_rate" -> wrap(FiniteMath.nominalRate(a[0], a[1].toLong()))
        "f32:nominal_rate" -> wrap(FiniteMath.nominalRate(a[0].toFloat(), a[1].toLong()))
        "f64:time_to_multiple" -> wrap(FiniteMath.timeToMultiple(a[0], a[1]))
        "f32:time_to_multiple" -> wrap(FiniteMath.timeToMultiple(a[0].toFloat(), a[1].toFloat()))
        "f64:annuity_pv" -> wrap(FiniteMath.annuityPv(a[0], a[1], a[2], w))
        "f32:annuity_pv" -> wrap(FiniteMath.annuityPv(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), w))
        "f64:annuity_fv" -> wrap(FiniteMath.annuityFv(a[0], a[1], a[2], w))
        "f32:annuity_fv" -> wrap(FiniteMath.annuityFv(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), w))
        "f64:growing_annuity_pv" -> wrap(FiniteMath.growingAnnuityPv(a[0], a[1], a[2], a[3]))
        "f32:growing_annuity_pv" -> wrap(FiniteMath.growingAnnuityPv(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), a[3].toFloat()))
        "f64:perpetuity" -> wrap(FiniteMath.perpetuity(a[0], a[1], w))
        "f32:perpetuity" -> wrap(FiniteMath.perpetuity(a[0].toFloat(), a[1].toFloat(), w))
        "f64:growing_perpetuity" -> wrap(FiniteMath.growingPerpetuity(a[0], a[1], a[2]))
        "f32:growing_perpetuity" -> wrap(FiniteMath.growingPerpetuity(a[0].toFloat(), a[1].toFloat(), a[2].toFloat()))
        "f64:sinking_fund_payment" -> wrap(FiniteMath.sinkingFundPayment(a[0], a[1], a[2], w))
        "f32:sinking_fund_payment" -> wrap(FiniteMath.sinkingFundPayment(a[0].toFloat(), a[1].toFloat(), a[2].toFloat(), w))
        "f64:straight_line" -> wrap(FiniteMath.straightLine(a[0], a[1], a[2].toLong()))
        "f32:straight_line" -> wrap(FiniteMath.straightLine(a[0].toFloat(), a[1].toFloat(), a[2].toLong()))
        "f64:declining_balance" -> wrap(FiniteMath.decliningBalance(a[0], a[1], a[2].toLong(), a[3].toLong()))
        "f32:declining_balance" -> wrap(FiniteMath.decliningBalance(a[0].toFloat(), a[1].toFloat(), a[2].toLong(), a[3].toLong()))
        "f64:double_declining_balance" -> wrap(FiniteMath.doubleDecliningBalance(a[0], a[1], a[2].toLong(), a[3].toLong()))
        "f32:double_declining_balance" -> wrap(FiniteMath.doubleDecliningBalance(a[0].toFloat(), a[1].toFloat(), a[2].toLong(), a[3].toLong()))
        "f64:sum_of_years_digits" -> wrap(FiniteMath.sumOfYearsDigits(a[0], a[1], a[2].toLong(), a[3].toLong()))
        "f32:sum_of_years_digits" -> wrap(FiniteMath.sumOfYearsDigits(a[0].toFloat(), a[1].toFloat(), a[2].toLong(), a[3].toLong()))
        "f64:balance_after" -> wrap(FiniteMath.balanceAfter(a[0], a[1].toLong(), a[2], a[3].toLong()))
        "f32:balance_after" -> wrap(FiniteMath.balanceAfter(a[0].toFloat(), a[1].toLong(), a[2].toFloat(), a[3].toLong()))
        "f64:total_interest" -> wrap(FiniteMath.totalInterest(a[0], a[1].toLong(), a[2]))
        "f32:total_interest" -> wrap(FiniteMath.totalInterest(a[0].toFloat(), a[1].toLong(), a[2].toFloat()))
        "f64:total_paid" -> wrap(FiniteMath.totalPaid(a[0], a[1].toLong(), a[2]))
        "f32:total_paid" -> wrap(FiniteMath.totalPaid(a[0].toFloat(), a[1].toLong(), a[2].toFloat()))
        "f64:npv" -> wrap(FiniteMath.npv(a[0], (sl(a, 1, a.size - 1))))
        "f32:npv" -> wrap(FiniteMath.npv(a[0].toFloat(), fl(sl(a, 1, a.size - 1))))
        "f64:irr" -> wrap(FiniteMath.irr((sl(a, 0, a.length))))
        "f32:irr" -> wrap(FiniteMath.irr(fl(sl(a, 0, a.length))))
        "f64:mirr" -> wrap(FiniteMath.mirr((sl(a, 2, a.size - 2)), a[0], a[1]))
        "f32:mirr" -> wrap(FiniteMath.mirr(fl(sl(a, 2, a.size - 2)), a[0].toFloat(), a[1].toFloat()))
        "f64:add" -> wrap(FiniteMath.add(a[0].toInt(), a[1].toInt(), (sl(a, 2, a[0].toInt() * a[1].toInt())), (sl(a, 2 + a[0].toInt() * a[1].toInt(), a[0].toInt() * a[1].toInt()))))
        "f32:add" -> wrap(FiniteMath.add(a[0].toInt(), a[1].toInt(), fl(sl(a, 2, a[0].toInt() * a[1].toInt())), fl(sl(a, 2 + a[0].toInt() * a[1].toInt(), a[0].toInt() * a[1].toInt()))))
        "f64:multiply" -> wrap(FiniteMath.multiply(a[0].toInt(), a[1].toInt(), a[2].toInt(), (sl(a, 3, a[0].toInt() * a[1].toInt())), (sl(a, 3 + a[0].toInt() * a[1].toInt(), a[1].toInt() * a[2].toInt()))))
        "f32:multiply" -> wrap(FiniteMath.multiply(a[0].toInt(), a[1].toInt(), a[2].toInt(), fl(sl(a, 3, a[0].toInt() * a[1].toInt())), fl(sl(a, 3 + a[0].toInt() * a[1].toInt(), a[1].toInt() * a[2].toInt()))))
        "f64:power" -> wrap(FiniteMath.power(a[0].toInt(), (sl(a, 2, a[0].toInt() * a[0].toInt())), a[1].toLong()))
        "f32:power" -> wrap(FiniteMath.power(a[0].toInt(), fl(sl(a, 2, a[0].toInt() * a[0].toInt())), a[1].toLong()))
        "f64:determinant" -> wrap(FiniteMath.determinant(a[0].toInt(), (sl(a, 1, a[0].toInt() * a[0].toInt()))))
        "f32:determinant" -> wrap(FiniteMath.determinant(a[0].toInt(), fl(sl(a, 1, a[0].toInt() * a[0].toInt()))))
        "f64:solve" -> wrap(FiniteMath.solve(a[0].toInt(), (sl(a, 1, a[0].toInt() * a[0].toInt())), (sl(a, 1 + a[0].toInt() * a[0].toInt(), a[0].toInt()))))
        "f32:solve" -> wrap(FiniteMath.solve(a[0].toInt(), fl(sl(a, 1, a[0].toInt() * a[0].toInt())), fl(sl(a, 1 + a[0].toInt() * a[0].toInt(), a[0].toInt()))))
        "f64:inverse" -> wrap(FiniteMath.inverse(a[0].toInt(), (sl(a, 1, a[0].toInt() * a[0].toInt()))))
        "f32:inverse" -> wrap(FiniteMath.inverse(a[0].toInt(), fl(sl(a, 1, a[0].toInt() * a[0].toInt()))))
        "f64:is_row_stochastic" -> wrap(FiniteMath.isRowStochastic(a[0].toInt(), (sl(a, 2, a[0].toInt() * a[0].toInt())), a[1]))
        "f32:is_row_stochastic" -> wrap(FiniteMath.isRowStochastic(a[0].toInt(), fl(sl(a, 2, a[0].toInt() * a[0].toInt())), a[1].toFloat()))
        "f64:distribution_after" -> wrap(FiniteMath.distributionAfter(a[0].toInt(), (sl(a, 2, a[0].toInt() * a[0].toInt())), (sl(a, 2 + a[0].toInt() * a[0].toInt(), a[0].toInt())), a[1].toLong()))
        "f32:distribution_after" -> wrap(FiniteMath.distributionAfter(a[0].toInt(), fl(sl(a, 2, a[0].toInt() * a[0].toInt())), fl(sl(a, 2 + a[0].toInt() * a[0].toInt(), a[0].toInt())), a[1].toLong()))
        "f64:stationary_distribution" -> wrap(FiniteMath.stationaryDistribution(a[0].toInt(), (sl(a, 1, a[0].toInt() * a[0].toInt()))))
        "f32:stationary_distribution" -> wrap(FiniteMath.stationaryDistribution(a[0].toInt(), fl(sl(a, 1, a[0].toInt() * a[0].toInt()))))
        "f64:fundamental_matrix" -> wrap(FiniteMath.fundamentalMatrix(a[0].toInt(), (sl(a, 1, a[0].toInt() * a[0].toInt()))))
        "f32:fundamental_matrix" -> wrap(FiniteMath.fundamentalMatrix(a[0].toInt(), fl(sl(a, 1, a[0].toInt() * a[0].toInt()))))
        "f64:expected_steps" -> wrap(FiniteMath.expectedSteps(a[0].toInt(), (sl(a, 1, a[0].toInt() * a[0].toInt()))))
        "f32:expected_steps" -> wrap(FiniteMath.expectedSteps(a[0].toInt(), fl(sl(a, 1, a[0].toInt() * a[0].toInt()))))
        "f64:absorption_probabilities" -> wrap(FiniteMath.absorptionProbabilities(a[0].toInt(), a[1].toInt(), (sl(a, 2, a[0].toInt() * a[0].toInt())), (sl(a, 2 + a[0].toInt() * a[0].toInt(), a[0].toInt() * a[1].toInt()))))
        "f32:absorption_probabilities" -> wrap(FiniteMath.absorptionProbabilities(a[0].toInt(), a[1].toInt(), fl(sl(a, 2, a[0].toInt() * a[0].toInt())), fl(sl(a, 2 + a[0].toInt() * a[0].toInt(), a[0].toInt() * a[1].toInt()))))
        "f64:schedule" -> wrap(rec(FiniteMath.schedule(a[0], a[1].toLong(), a[2]), a[3].toInt()))
        "f32:schedule" -> wrap(rec(FiniteMath.schedule(a[0].toFloat(), a[1].toLong(), a[2].toFloat()), a[3].toInt()))
    else -> throw IllegalStateException("no replay for $key")
}

private fun normal(s: String) = s.replace("_", "").lowercase(Locale.ROOT)

private fun replayFile(file: String, f32: Boolean, failures: MutableList<String>, seen: MutableSet<String>) {
    val eps = if (f32) Math.scalb(1.0, -23) else Math.scalb(1.0, -52)
    var rows = 0
    for (line in File("tests/fixtures/$file").readLines()) {
        if (line.startsWith("#") || line.startsWith("function") || line.isBlank()) continue
        val f = line.split("\t")
        val name = f[0]
        val key = (if (f32) "f32:" else "f64:") + name
        val w = if (f[2] == "begin") When.BEGIN else When.END
        val a = list(f[3])
        val id = "$file $name case ${f[1]}"
        seen.add(key)
        rows++
        if (f[4].startsWith("err:")) {
            replayError(id, key, f[4], a, w, failures)
            continue
        }
        replayValue(id, key, f, a, w, eps, failures)
    }
    println("$file: $rows rows replayed")
}

private fun replayError(id: String, key: String, expect: String, a: DoubleArray, w: When, failures: MutableList<String>) {
    val tag = expect.split(":")
    try {
        dispatch(key, a, w)
        failures.add("$id: expected error ${tag[1]}, got a value")
    } catch (e: FiniteMathException) {
        if (normal(e.kind().name) != normal(tag[1])) {
            failures.add("$id: expected error ${tag[1]}, got ${e.kind()}")
        } else if (tag.size > 2 && e.field().isNotEmpty() && normal(e.field()) != normal(tag[2])) {
            failures.add("$id: expected input ${tag[2]}, got ${e.field()}")
        }
    }
}

private fun replayValue(id: String, key: String, f: List<String>, a: DoubleArray, w: When, eps: Double, failures: MutableList<String>) {
    val o = list(f[4])
    val scale = list(f[5])
    val k = number(f[6])
    val y = try {
        dispatch(key, a, w)
    } catch (e: FiniteMathException) {
        failures.add("$id: unexpected ${e.message}")
        return
    }
    if (y.size != o.size) {
        failures.add("$id: length ${y.size} differs from ${o.size}")
        return
    }
    for (i in o.indices) {
        val s = if (scale.size == 1) scale[0] else scale[i]
        val err = abs(y[i] - o[i])
        if (!(err <= k * eps * s)) {
            failures.add("$id element $i: got ${y[i]}, data ${o[i]}, tolerance ${k * eps * s}")
        }
    }
}

private fun camelOf(name: String): String =
    name.split("_").mapIndexed { i, p -> if (i == 0) p else p.replaceFirstChar { it.uppercase() } }.joinToString("")

private fun replay() {
    val failures = mutableListOf<String>()
    val seen = sortedSetOf<String>()
    replayFile("finite.tsv", false, failures, seen)
    replayFile("finite_f32.tsv", true, failures, seen)
    if (seen.size < 10) failures.add("only ${seen.size} function forms were replayed")
    val replayed = seen.map { camelOf(it.substringAfter(":")) }.toSet()
    val wrapped = File(WRAPPER_DIR).listFiles()!!.filter { it.name == "FiniteMath.kt" }
        .flatMap { Regex("""^    fun (\w+)\(""", RegexOption.MULTILINE).findAll(it.readText()).map { m -> m.groupValues[1] }.toList() }
        .toSortedSet()
    for (name in wrapped.filter { it !in replayed }) {
        println("no replay data: $name (the data files have no row for this function; a Kotlin call is checked by the coverage test)")
    }
    if (failures.isNotEmpty()) {
        failures.take(30).forEach { println(it) }
        fail("${failures.size} replay failures")
    }
    println("replay ok")
}

private fun headerFunctions(): List<String> {
    val pattern = Regex("""^[\w ]+\*?\s?\*?(rm_finite_\w+)\(""", RegexOption.MULTILINE)
    return HEADERS.flatMap { h -> pattern.findAll(File(h).readText()).map { it.groupValues[1] }.toList() }
}

private fun coverage() {
    val names = headerFunctions()
    if (names.isEmpty()) fail("the header parse found no function")
    val wrapper = File(WRAPPER_DIR).listFiles()!!.filter { it.name.endsWith(".kt") }.joinToString("\n") { it.readText() }
    val omitted = File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }.map { line ->
        val parts = line.split("\t")
        if (parts.size != 2 || parts[1].isBlank()) fail("kotlin/not-in-this-package.tsv: a line needs a function, a tab and a reason: $line")
        parts[0]
    }.toSet()
    val missing = names.filter { !wrapper.contains("`$it`") && it !in omitted }
    if (missing.isNotEmpty()) fail("No Kotlin call and no line in kotlin/not-in-this-package.tsv for: $missing")
    println("coverage ok: ${names.size} functions, ${omitted.size} with a named reason")
}

private inline fun expect(call: () -> Unit): FiniteMathException {
    try {
        call()
    } catch (e: FiniteMathException) {
        return e
    }
    fail("no exception")
}

private fun errors() {
    var e = expect { FiniteMath.fv(rate = -1.0, nper = 10.0, pmt = -100.0, pv = 0.0) }
    check(e.kind() == ErrorKind.INVALID_INPUT, "kind of fv(rate -1): ${e.kind()}")
    check(e.field() == "rate" && e.position() == 0, "field of fv(rate -1): ${e.field()}")
    e = expect { FiniteMath.fv(0.05f, Float.NaN, -100f, 0f, When.BEGIN) }
    check(e.kind() == ErrorKind.INVALID_INPUT && e.field() == "nper", "float form: ${e.message}")
    e = expect { FiniteMath.add(2, 2, DoubleArray(3), DoubleArray(4)) }
    check(e.kind() == ErrorKind.LENGTH_MISMATCH && e.field() == "a", "length kind")
    e = expect { FiniteMath.inverse(2, doubleArrayOf(1.0, 2.0, 2.0, 4.0)) }
    check(e.kind() == ErrorKind.SINGULAR, "singular kind: ${e.kind()}")
    e = expect { FiniteMath.schedule(0.01, -1, 100.0) }
    check(e.kind() == ErrorKind.INVALID_INPUT && e.field() == "nper", "nper out of range")
    // The process goes on after an error, and the default of `when` is the end of the period.
    check(FiniteMath.fv(rate = 0.0, nper = 0.0, pmt = -100.0, pv = -100.0) == 100.0, "fv after error")
    val table = FiniteMath.schedule(rate = 0.01, nper = 12, principal = 1000.0)
    check(table.size == 12 && table[0].number == 1L && abs(table[11].balance) < 1e-9, "schedule")
    check(FiniteMath.version().isNotEmpty(), "version")
    measured()
    println("errors ok")
}

private fun measured() {
    val plain = FiniteMath.pmt(0.06 / 12, 360.0, 200000.0, 0.0, When.END)
    val result = FiniteMath.pmt(Measured(0.06 / 12, 0.0002), Measured.exact(360.0), Measured(200000.0, 1000.0), Measured.exact(0.0))
    check(result.value().toRawBits() == plain.toRawBits(), "the measured value has the bits of the plain call")
    check(result.stdDev() > 0.0, "the standard deviation is positive")
    val bad = expect { Measured(1.0, -1.0) }
    check(bad.kind() == ErrorKind.INVALID_STD_DEV, "bad standard deviation: ${bad.kind()}")
}

private fun section(text: String, start: String): String {
    val from = text.indexOf(start)
    if (from < 0) fail("kotlin/README.md has no section $start")
    return text.substring(from)
}

private fun page() {
    val text = File("kotlin/README.md").readText()
    check(!text.contains("<!-- package: in preparation -->"), "the page still says the package is in preparation")
    for (heading in listOf("## What it does", "## Install", "## A complete example", "## How to read an error", "## Release notes")) {
        section(text, heading)
    }
    val example = section(text, "## A complete example")
    check(example.contains("```kotlin") && example.contains("```text"), "the example has no code block or no output block")
    val wrapper = File(WRAPPER_DIR, "FiniteMath.kt").readText()
    val table = section(text, "<!-- BEGIN GENERATED FUNCTIONS -->")
    val names = Regex("""^    fun (\w+)\(""", RegexOption.MULTILINE).findAll(wrapper).map { it.groupValues[1] }.toSet()
    val missing = names.filter { !table.contains("| `$it` |") }
    if (missing.isNotEmpty()) fail("the function table of the page has no line for: $missing")
    for (name in File("kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }.map { it.substringBefore("\t") }) {
        check(File("kotlin/not-in-this-package.tsv").readText().contains(name), "tsv line $name")
    }
    println("page ok: ${names.size} function names in the table")
}

fun main(args: Array<String>) {
    try {
        when (args.firstOrNull()) {
            "coverage" -> coverage()
            "replay" -> replay()
            "errors" -> errors()
            "page" -> page()
            else -> fail("usage: TestMainKt coverage|replay|errors|page")
        }
    } catch (e: TestFailure) {
        throw e
    }
}
