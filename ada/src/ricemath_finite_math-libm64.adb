with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Ricemath_Finite_Math.Libm64
  with SPARK_Mode => Off  --  Float arithmetic units are outside SPARK.
is
   package Elementary is new
     Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   Infinity : constant Long_Float := From_Bits (16#7FF0_0000_0000_0000#);
   Nan      : constant Long_Float := From_Bits (16#7FF8_0000_0000_0000#);

   function Scalbn (X : Long_Float; N : Integer) return Long_Float
   is (Long_Float'Scaling (X, N));

   function Exp (X : Long_Float) return Long_Float is
   begin
      return Elementary.Exp (X);
   exception
      when Constraint_Error =>
         return (if X < 0.0 then 0.0 else Infinity);
   end Exp;

   function Log (X : Long_Float) return Long_Float is
   begin
      if X = 0.0 then
         return -Infinity;
      elsif X < 0.0 then
         return Nan;
      end if;
      return Elementary.Log (X);
   end Log;

   function Sqrt (X : Long_Float) return Long_Float is
   begin
      if X < 0.0 then
         return Nan;
      end if;
      return Elementary.Sqrt (X);
   end Sqrt;

end Ricemath_Finite_Math.Libm64;
