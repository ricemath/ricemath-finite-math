with Ricemath_Finite_Math.Measured;
with Ricemath_Finite_Math.Numeric;

generic
   type Real is digits <>;
package Ricemath_Finite_Math.Periods_Rate with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Numbers is new Ricemath_Finite_Math.Numeric (Real);
   subtype Scalar_Result is Numbers.Scalar_Result;
   package Meas is new Ricemath_Finite_Math.Measured (Real);
   subtype Measured is Meas.Measured;
   subtype Measured_Result is Meas.Measured_Result;
   subtype Correlation is Meas.Correlation;
   --  Periods to reach Fv from Pv with payment Pmt; Rate > -1 per period.
   --  ln_1p(-Rate*(Fv+Pv)/(Pmt*(1+Rate*w)+Pv*Rate))/ln_1p(Rate);
   --  at zero rate: -(Fv+Pv)/Pmt. Units: a period count, may be fractional.
   --  Invalid_Input: nonfinite or rate <= -1; No_Value: zero denominator,
   --  no real logarithm, or a nonfinite result.
   function Nper
     (Rate, Payment, Present_Value, Future_Value : Real; W : When_Kind)
      return Scalar_Result;
   --  Rate per period that solves Fv+Pv*g+Pmt*(1+r*w)*A = 0, where
   --  g = exp(Nper*ln_1p(r)) and A = expm1(Nper*ln_1p(r))/r (Nper at zero).
   --  The shared grid solver gives the root nearest to zero.
   --  Invalid_Input: nonfinite or Nper <= 0; No_Solution: no sign change;
   --  No_Value: nonfinite result.
   function Rate
     (Nper, Payment, Present_Value, Future_Value : Real; W : When_Kind)
      return Scalar_Result;
   --  Measured overloads: same names and argument order, each real input a
   --  Measured; Corr is optional. Plain calls are unchanged.
   --  Inputs in the order Rate, Payment, Present_Value, Future_Value (Nper).
   function Nper
     (Rate, Payment, Present_Value, Future_Value : Measured;
      W                                          : When_Kind;
      Corr                                       : Correlation :=
        Meas.No_Correlation) return Measured_Result;
   function Rate
     (Nper, Payment, Present_Value, Future_Value : Measured;
      W                                          : When_Kind;
      Corr                                       : Correlation :=
        Meas.No_Correlation) return Measured_Result;
end Ricemath_Finite_Math.Periods_Rate;
