--  Binary64 helpers use Ada elementary functions. Results are compared
--  with fixture tolerances, rather than requiring identical Rust bits.

package Ricemath_Finite_Math.Libm64
  with SPARK_Mode => Off  --  Float arithmetic units are outside SPARK.
is

   function Scalbn (X : Long_Float; N : Integer) return Long_Float;
   function Exp (X : Long_Float) return Long_Float;
   function Log (X : Long_Float) return Long_Float;
   function Sqrt (X : Long_Float) return Long_Float;

end Ricemath_Finite_Math.Libm64;
