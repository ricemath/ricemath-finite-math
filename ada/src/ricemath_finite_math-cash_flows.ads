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
   --  Rates are decimal rates per interval. Results keep the amount unit
   --  for Npv and are rates per interval for Irr and Mirr.
   function Npv (Rate : Real; Values : Vector) return Scalar_Result;
   --  Sum Values(t)*exp(-t*log(1+Rate)), with compensated summation.
   --  Invalid_Input for Rate <= -1, nonfinite inputs or an empty series;
   --  No_Value for a nonfinite sum.
   function Irr (Values : Vector) return Scalar_Result;
   --  Root of Npv(r, Values), smallest |r| found on the shared solver grid.
   --  Invalid_Input for fewer than two or nonfinite values; No_Solution
   --  for missing positive/negative values or no root on the grid.
   function Mirr
     (Values : Vector; Finance_Rate, Reinvest_Rate : Real)
      return Scalar_Result;
   --  (positive NPV/negative NPV)**(1/(n-1))*(1+Reinvest_Rate)-1.
   --  Invalid_Input for fewer than two or nonfinite values, or invalid rates;
   --  No_Solution for missing signs; No_Value for a nonfinite calculation.
end Ricemath_Finite_Math.Cash_Flows;
