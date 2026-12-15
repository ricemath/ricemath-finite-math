--  The bracketing root solver (design point M6). Rate and IRR use it.

generic
   type Real is digits <>;
package Ricemath_Finite_Math.Solver
  with SPARK_Mode => Off  --  Float arithmetic units are outside SPARK.
is

   type Residual is access function (X : Real) return Real;

   type Root_Result is record
      Value : Real := 0.0;
      Err   : Error;
   end record;
   --  Err.Kind = Ok when Value holds a root.

   function Expm1 (X : Real) return Real;
   --  exp (X) - 1 without loss of accuracy near zero.

   function Refine
     (F : Residual; Lo, Hi, F_Lo, F_Hi : Real) return Real;
   --  Root of F in [Lo, Hi] where F (Lo) and F (Hi) have opposite signs.
   --  Formula: Illinois steps (regula falsi with a halved end value); every
   --  third step is a bisection step when the last three steps did not halve
   --  the bracket. It stops when F is exactly 0 or NaN, when the midpoint
   --  equals an end, or when Hi - Lo <= 4 * Epsilon * max (|Lo|, |Hi|).
   --  Units: the unit of X. Errors: none. Returns the end with the smaller
   --  |F| when the loop ends without a zero.

   function Nearest_Root (F : Residual) return Root_Result;
   --  Root of F (r) with the smallest |r| among the sign changes that the
   --  grid finds, for r in (-1, e^14 - 1]. Formula: grid in u = ln (1 + r),
   --  points 0 and +-1e-3 * 1.25**j up to u = 14 and down to u = -40.
   --  Units: r is a rate per period. Errors: No_Solution when the grid has
   --  no sign change and no zero.

   function Pick (Have_Best : Boolean; Best, R : Real) return Real;
   --  Candidate with the smaller |r|; the first one wins a tie.

end Ricemath_Finite_Math.Solver;
