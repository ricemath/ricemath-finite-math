\name{lp_solve_steps}
\alias{lp_solve_steps}
\title{Solve a linear program and give each tableau}
\usage{lp_solve_steps(sense, c, a, relations, b, on_tableau = NULL)}
\arguments{
\item{sense}{"max" or "min".}
\item{c}{Objective coefficients, n values (numbers or fractions such as "3/4").}
\item{a}{Matrix of m rows and n columns.}
\item{relations}{m values: "<=", "=" or ">=".}
\item{b}{Right sides, m values.}
\item{on_tableau}{NULL, or a function that is called with each tableau after the solve.}
}
\description{Exact simplex method. The result has status and tableaux. Each tableau has phase, entering and leaving (NA when none; 1-based), rows, cols and cells, a character matrix of fractions. The last row is the cost row and the last column is the right side.}
