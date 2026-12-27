// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.finitemath.kotlin

import com.ricemath.finitemath.LinearProgramming.ExactResult
import com.ricemath.finitemath.LinearProgramming.Fraction
import com.ricemath.finitemath.LinearProgramming.Relation
import com.ricemath.finitemath.LinearProgramming.Result
import com.ricemath.finitemath.LinearProgramming.Sense
import com.ricemath.finitemath.LinearProgramming.Status
import com.ricemath.finitemath.LinearProgramming.Step

/** LinearProgramming: named and default arguments over the Java class `LinearProgramming`. */
object LinearProgramming {
    /**
     * Solves with doubles.
     *
     * @param sense maximize or minimize
     * @param c objective coefficients, n values
     * @param a constraint matrix, m*n values, row-major
     * @param relations one relation per row
     * @param b right sides, m values
     * @return the result
     * @throws FiniteMathException when an input is invalid
     * @see C function: `rm_finite_lp_solve`
     */
    fun solve(sense: Sense, c: DoubleArray, a: DoubleArray, relations: Array<Relation>, b: DoubleArray): Result = com.ricemath.finitemath.LinearProgramming.solve(sense, c, a, relations, b)

    /**
     * Solves in exact fractions.
     *
     * @param sense maximize or minimize
     * @param c objective coefficients, n values
     * @param a constraint matrix, m*n values, row-major
     * @param relations one relation per row
     * @param b right sides, m values
     * @return the result
     * @throws FiniteMathException when an input is invalid or a result does not fit 64 bits
     * @see C function: `rm_finite_lp_solve_exact`
     */
    fun solveExact(sense: Sense, c: Array<Fraction>, a: Array<Fraction>, relations: Array<Relation>, b: Array<Fraction>): ExactResult = com.ricemath.finitemath.LinearProgramming.solveExact(sense, c, a, relations, b)

    /**
     * Solves and calls the callback for each tableau.
     *
     * @param sense maximize or minimize
     * @param c objective coefficients, n values
     * @param a constraint matrix, m*n values, row-major
     * @param relations one relation per row
     * @param b right sides, m values
     * @param callback gets each tableau; return true to stop (the call then throws). An exception stops the solve and is thrown again here, never across the C call
     * @return the end state
     * @throws FiniteMathException when an input is invalid or the callback stopped the solve
     * @see C function: `rm_finite_lp_solve_steps`
     */
    fun solveSteps(sense: Sense, c: Array<Fraction>, a: Array<Fraction>, relations: Array<Relation>, b: Array<Fraction>, callback: (Step) -> Boolean): Status = com.ricemath.finitemath.LinearProgramming.solveSteps(sense, c, a, relations, b, callback)
}
