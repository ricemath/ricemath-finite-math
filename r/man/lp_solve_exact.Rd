\name{lp_solve_exact}
\alias{lp_solve_exact}
\title{Solve a linear program in exact fractions}
\usage{lp_solve_exact(sense, c, a, relations, b)}
\arguments{
\item{sense}{"max" or "min".}
\item{c}{Objective coefficients, n values.}
\item{a}{Matrix of m rows and n columns.}
\item{relations}{m values: "<=", "=" or ">=".}
\item{b}{Right sides, m values.}
}
\description{Simplex method. The result has status, x, objective, slack, dual and reduced_cost. The exact form takes and gives character fractions such as "3/4".}
