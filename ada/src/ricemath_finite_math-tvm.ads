with Ricemath_Finite_Math.Measured;
with Ricemath_Finite_Math.Numeric;

generic
   type Real is digits <>;
package Ricemath_Finite_Math.Tvm with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Numbers is new Ricemath_Finite_Math.Numeric (Real);
   subtype Scalar_Result is Numbers.Scalar_Result;
   package Meas is new Ricemath_Finite_Math.Measured (Real);
   subtype Measured is Meas.Measured;
   subtype Measured_Result is Meas.Measured_Result;
   subtype Correlation is Meas.Correlation;
   --  Cash received is positive, cash paid is negative. W is the timing.
   --  Rate > -1 per period; Nper >= 0 (Pmt: Nper > 0); amounts match.
   --  With x = Nper*ln(1+Rate) and c = 1+Rate*w:
   --  -(Present*e^x + Payment*c*expm1(x)/Rate); at zero: -(Pv+Pmt*Nper).
   --  Invalid_Input: nonfinite or rate <= -1 or Nper < 0; No_Value: overflow.
   function Fv
     (Rate, Nper, Payment, Present_Value : Real; W : When_Kind)
      return Scalar_Result;
   --  -(Future+Payment*c*expm1(x)/Rate)/e^x; at zero: -(Fv+Pmt*Nper).
   --  Large x divides in the form e^(-x). Errors as for Fv.
   function Pv
     (Rate, Nper, Payment, Future_Value : Real; W : When_Kind)
      return Scalar_Result;
   --  -(Future+Present*e^x)*Rate/(c*expm1(x)); at zero: -(Fv+Pv)/Nper.
   --  Invalid_Input also for Nper <= 0. No_Value: nonfinite result.
   function Pmt
     (Rate, Nper, Present_Value, Future_Value : Real; W : When_Kind)
      return Scalar_Result;
   --  Measured overloads: same names and argument order, each real input a
   --  Measured; Corr is optional. Plain calls are unchanged.
   function Fv
     (Rate, Nper, Payment, Present_Value : Measured;
      W                                  : When_Kind;
      Corr                               : Correlation := Meas.No_Correlation)
      return Measured_Result;
   function Pv
     (Rate, Nper, Payment, Future_Value : Measured;
      W                                 : When_Kind;
      Corr                              : Correlation := Meas.No_Correlation)
      return Measured_Result;
   function Pmt
     (Rate, Nper, Present_Value, Future_Value : Measured;
      W                                       : When_Kind;
      Corr                                    : Correlation :=
        Meas.No_Correlation) return Measured_Result;
end Ricemath_Finite_Math.Tvm;
