with Ricemath_Finite_Math.Numeric;

generic
   type Real is digits <>;
package Ricemath_Finite_Math.Cash_Flows with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Numbers is new Ricemath_Finite_Math.Numeric (Real);
   subtype Scalar_Result is Numbers.Scalar_Result;
   type Vector is array (Positive range <>) of Real;
   --  Values are amounts in one unit at equal intervals, starting at time 0.
   --  Decimal rates per interval. Npv returns amounts; Irr/Mirr return rates.
   function Npv (Rate : Real; Values : Vector) return Scalar_Result;
   --  Sum Values(t)*exp(-t*log(1+Rate)), with compensated summation.
   --  Invalid_Input: rate <= -1, nonfinite or empty inputs; No_Value: nonfinite sum.
   function Irr (Values : Vector) return Scalar_Result;
   --  Root of Npv(r, Values), smallest |r| found on the shared solver grid.
   --  Invalid_Input: <2 or nonfinite values; No_Solution: missing signs/root.
   function Mirr
     (Values : Vector; Finance_Rate, Reinvest_Rate : Real)
      return Scalar_Result;
   --  (positive NPV/negative NPV)**(1/(n-1))*(1+Reinvest_Rate)-1.
   --  Invalid_Input: values/rates; No_Solution: missing signs; No_Value: nonfinite.
end Ricemath_Finite_Math.Cash_Flows;
