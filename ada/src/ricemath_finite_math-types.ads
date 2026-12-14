--  The public structs of the crate, generic over the float type.
generic
   type Real is digits <>;
package Ricemath_Finite_Math.Types
  with SPARK_Mode => Off  --  Float arithmetic units are outside SPARK.
is

   type Period is record
      Number    : Positive := 1;
      Payment   : Real := 0.0;
      Interest  : Real := 0.0;
      Principal : Real := 0.0;
      Balance   : Real := 0.0;
   end record;
   --  One payment of an amortizing loan, textbook sign convention.

   function Factor (W : When_Kind) return Real
   is (case W is when End_Of_Period => 0.0, when Begin_Of_Period => 1.0);
   --  0 for End_Of_Period, 1 for Begin_Of_Period.

end Ricemath_Finite_Math.Types;
