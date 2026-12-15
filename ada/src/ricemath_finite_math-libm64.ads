--  Ports of the libm 0.2.16 functions that the Rust Float trait uses,
--  for binary64 (Long_Float). They give the same bits as the Rust crate.
--  Origin: FreeBSD msun (e_exp.c, e_log.c), see the notice in the body.

package Ricemath_Finite_Math.Libm64
  with SPARK_Mode => Off  --  Float arithmetic units are outside SPARK.
is

   function Scalbn (X : Long_Float; N : Integer) return Long_Float;
   function Exp (X : Long_Float) return Long_Float;
   function Log (X : Long_Float) return Long_Float;
   function Sqrt (X : Long_Float) return Long_Float;

end Ricemath_Finite_Math.Libm64;
