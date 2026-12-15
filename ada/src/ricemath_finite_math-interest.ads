with Ricemath_Finite_Math.Numeric;

generic
   type Real is digits <>;
package Ricemath_Finite_Math.Interest with
    SPARK_Mode => Off --  Float arithmetic is outside SPARK.
is
   package Numbers is new Ricemath_Finite_Math.Numeric (Real);
   subtype Scalar_Result is Numbers.Scalar_Result;
   subtype Count is Numbers.Count;
   --  All functions: Invalid_Input for nonfinite floats or invalid domains;
   --  No_Value for a nonfinite result. Principal is a signed currency amount.
   --  Principal*Rate*Time; decimal rate per time unit; Time>=0.
   function Simple_Interest
     (Principal, Rate, Time : Real) return Scalar_Result;
   --  Principal*exp(m*Years*log1p(Annual_Rate/m)); m>=1, rate/m>-1, Years>=0.
   --  Returns currency; Annual_Rate is a nominal annual decimal rate.
   function Compound_Amount
     (Principal, Annual_Rate : Real; Periods_Per_Year : Count; Years : Real)
      return Scalar_Result;
   --  Principal*exp(Annual_Rate*Years); annual decimal rate, Years>=0.
   --  Returns currency; any finite annual rate is valid.
   function Continuous_Amount
     (Principal, Annual_Rate, Years : Real) return Scalar_Result;
   --  expm1(m*log1p(Nominal_Rate/m)); m>=1, Nominal_Rate/m>-1.
   --  Converts nominal annual decimal rate to effective annual decimal rate.
   function Effective_Rate
     (Nominal_Rate : Real; Periods_Per_Year : Count) return Scalar_Result;
   --  m*expm1(log1p(Effective_Rate)/m); m>=1, Effective_Rate>-1.
   --  Converts effective annual decimal rate to nominal annual decimal rate.
   function Nominal_Rate
     (Effective_Rate : Real; Periods_Per_Year : Count) return Scalar_Result;
   --  log(Multiple)/log1p(Rate); Rate>-1, Multiple>0; returns time periods.
   --  Rate is decimal per period; zero rate gives No_Value.
   function Time_To_Multiple (Rate, Multiple : Real) return Scalar_Result;
end Ricemath_Finite_Math.Interest;
