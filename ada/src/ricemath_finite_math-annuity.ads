with Ricemath_Finite_Math.Measured;
with Ricemath_Finite_Math.Numeric;

generic
   type Real is digits <>;
package Ricemath_Finite_Math.Annuity with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Numbers is new Ricemath_Finite_Math.Numeric (Real);
   subtype Scalar_Result is Numbers.Scalar_Result;
   package Meas is new Ricemath_Finite_Math.Measured (Real);
   subtype Measured is Meas.Measured;
   subtype Measured_Result is Meas.Measured_Result;
   subtype Correlation is Meas.Correlation;
   --  Decimal rates per period; Nper>=0; w=1 for Begin, else 0; amounts match.
   --  Invalid_Input: nonfinite/rate<=-1/term<0; No_Value: nonfinite result.
   --  Payment*(1+Rate*w)*(1-(1+Rate)**(-Nper))/Rate; at zero: Payment*Nper.
   function Annuity_Pv
     (Rate, Nper, Payment : Real; W : When_Kind) return Scalar_Result;
   --  Payment*(1+Rate*w)*((1+Rate)**Nper-1)/Rate; at zero: Payment*Nper.
   function Annuity_Fv
     (Rate, Nper, Payment : Real; W : When_Kind) return Scalar_Result;
   --  Payment*(1-((1+Growth)/(1+Rate))**Nper)/(Rate-Growth).
   --  Equal rates: Payment*Nper/(1+Rate); first payment at period 1.
   function Growing_Annuity_Pv
     (Rate, Growth, Nper, Payment : Real) return Scalar_Result;
   --  Payment*(1+Rate*w)/Rate. No_Value for Rate <= 0.
   function Perpetuity
     (Rate, Payment : Real; W : When_Kind) return Scalar_Result;
   --  Payment/(Rate-Growth), first at period 1; No_Value if Rate <= Growth.
   function Growing_Perpetuity
     (Rate, Growth, Payment : Real) return Scalar_Result;
   --  Future_Value*Rate/((1+Rate*w)*((1+Rate)**Nper-1)).
   --  At zero rate: Future_Value/Nper. Invalid_Input for Nper <= 0.
   function Sinking_Fund_Payment
     (Rate, Nper, Future_Value : Real; W : When_Kind) return Scalar_Result;
   --  Measured overloads: same names and argument order, each real input a
   --  Measured; Corr is optional. Plain calls are unchanged.
   function Annuity_Pv
     (Rate, Nper, Payment : Measured;
      W                   : When_Kind;
      Corr                : Correlation := Meas.No_Correlation)
      return Measured_Result;
   function Annuity_Fv
     (Rate, Nper, Payment : Measured;
      W                   : When_Kind;
      Corr                : Correlation := Meas.No_Correlation)
      return Measured_Result;
   function Growing_Annuity_Pv
     (Rate, Growth, Nper, Payment : Measured;
      Corr                        : Correlation := Meas.No_Correlation)
      return Measured_Result;
   function Perpetuity
     (Rate, Payment : Measured;
      W             : When_Kind;
      Corr          : Correlation := Meas.No_Correlation)
      return Measured_Result;
   function Growing_Perpetuity
     (Rate, Growth, Payment : Measured;
      Corr                  : Correlation := Meas.No_Correlation)
      return Measured_Result;
   function Sinking_Fund_Payment
     (Rate, Nper, Future_Value : Measured;
      W                        : When_Kind;
      Corr                     : Correlation := Meas.No_Correlation)
      return Measured_Result;
end Ricemath_Finite_Math.Annuity;
