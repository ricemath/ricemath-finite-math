with Ricemath_Finite_Math.Linsys;

generic
   type Real is digits <>;
package Ricemath_Finite_Math.Markov with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Lin is new Ricemath_Finite_Math.Linsys (Real);
   subtype Vector is Lin.Vector;
   --  True when all p(i,j)>=0 and every |sum_j p(i,j)-1|<=tol (dimensionless).
   --  n>=1; p has n*n row-major entries; tol is finite and >=0.
   --  Invalid_Input: n, nonfinite p or tol. Length_Mismatch: p.
   procedure Is_Row_Stochastic
     (N     : Natural;
      P     : Vector;
      Tol   : Real;
      Value : out Boolean;
      Err   : out Error);
   --  out = start * p**steps, by repeated vector-matrix products
   --  (probabilities). p has n*n entries; start, output, work have n.
   --  Steps=0 copies start. Invalid_Input: n, nonfinite p or start.
   --  Length_Mismatch: buffers. No_Value: nonfinite arithmetic.
   --  Initial output and work are ignored.
   procedure Distribution_After
     (N            : Natural;
      P, Start     : Vector;
      Steps        : Natural;
      Output, Work : in out Vector;
      Err          : out Error);
   --  Solve (p**T - I)*pi=0 with the last row replaced by sum(pi)=1.
   --  p has n*n entries, output n, work 2*n*n+n. Initial buffers ignored.
   --  Invalid_Input: n, size overflow, nonfinite p. Length_Mismatch: buffers.
   --  Singular: small pivot (as Solve). No_Value: nonfinite arithmetic.
   procedure Stationary_Distribution
     (N : Natural; P : Vector; Output, Work : in out Vector; Err : out Error);
end Ricemath_Finite_Math.Markov;
