with Ricemath_Finite_Math.Numeric;

generic
   type Real is digits <>;
package Ricemath_Finite_Math.Annuity with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Numbers is new Ricemath_Finite_Math.Numeric (Real);
   subtype Scalar_Result is Numbers.Scalar_Result;
   --  Rates are decimal rates per payment period; Nper counts periods.
   --  w is 1 for Begin_Of_Period and 0 for End_Of_Period.
   --  Future_Value is an amount in the same unit as Payment.
   --  Payment and results use the same amount unit and sign.
   --  All functions: Invalid_Input for nonfinite inputs or rates <= -1;
   --  No_Value for a nonfinite result. Finite terms must be nonnegative.
   function Annuity_Pv
     (Rate, Nper, Payment : Real; W : When_Kind) return Scalar_Result;
   --  Payment*(1+Rate*w)*(1-(1+Rate)**(-Nper))/Rate; at zero: Payment*Nper.
   function Annuity_Fv
     (Rate, Nper, Payment : Real; W : When_Kind) return Scalar_Result;
   --  Payment*(1+Rate*w)*((1+Rate)**Nper-1)/Rate; at zero: Payment*Nper.
   function Growing_Annuity_Pv
     (Rate, Growth, Nper, Payment : Real) return Scalar_Result;
   --  Payment*(1-((1+Growth)/(1+Rate))**Nper)/(Rate-Growth).
   --  Equal rates give Payment*Nper/(1+Rate); first payment at period 1.
   function Perpetuity
     (Rate, Payment : Real; W : When_Kind) return Scalar_Result;
   --  Payment*(1+Rate*w)/Rate. No_Value for Rate <= 0.
   function Growing_Perpetuity
     (Rate, Growth, Payment : Real) return Scalar_Result;
   --  Payment/(Rate-Growth); first payment at period 1.
   --  No_Value for Rate <= Growth.
   function Sinking_Fund_Payment
     (Rate, Nper, Future_Value : Real; W : When_Kind) return Scalar_Result;
   --  Future_Value*Rate/((1+Rate*w)*((1+Rate)**Nper-1)).
   --  At zero rate: Future_Value/Nper. Invalid_Input for Nper <= 0.
end Ricemath_Finite_Math.Annuity;
