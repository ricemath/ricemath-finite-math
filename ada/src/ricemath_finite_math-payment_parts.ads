with Ricemath_Finite_Math.Measured;
with Ricemath_Finite_Math.Numeric;

generic
   type Real is digits <>;
package Ricemath_Finite_Math.Payment_Parts with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Numbers is new Ricemath_Finite_Math.Numeric (Real);
   subtype Scalar_Result is Numbers.Scalar_Result;
   package Meas is new Ricemath_Finite_Math.Measured (Real);
   subtype Measured is Meas.Measured;
   subtype Measured_Result is Meas.Measured_Result;
   subtype Correlation is Meas.Correlation;
   --  Interest part of payment Per (first is 1). Rate is a decimal rate per
   --  period (> -1), Nper > 0 counts periods, Per in 1..Nper, Pv and Fv are
   --  amounts; money received is positive, paid is negative.
   --  Rate*Fv(Rate, Per-1, Payment, Pv, W), with Payment = Pmt(...).
   --  Begin: first interest is zero, later interest is divided by 1+Rate.
   --  Zero rate: zero. Invalid_Input in the order rate, nper, pv, fv, per;
   --  No_Value: nonfinite result.
   function Ipmt
     (Rate : Real; Per : Numbers.Count; Nper, Pv, Fv : Real; W : When_Kind)
      return Scalar_Result;
   --  Principal part of payment Per: Pmt - Ipmt, written as
   --  -(Pv+Fv)*Rate*g**(Per-1)/((1+Rate*w)*(g**Nper-1)), g = 1+Rate.
   --  Zero rate: the whole payment. Same units and errors as Ipmt.
   function Ppmt
     (Rate : Real; Per : Numbers.Count; Nper, Pv, Fv : Real; W : When_Kind)
      return Scalar_Result;
   --  Measured overloads: same names and argument order, each real input a
   --  Measured; Corr is optional. Plain calls are unchanged.
   function Ipmt
     (Rate           : Measured;
      Per            : Numbers.Count;
      Nper, Pv, Fv   : Measured;
      W              : When_Kind;
      Corr           : Correlation := Meas.No_Correlation)
      return Measured_Result;
   function Ppmt
     (Rate           : Measured;
      Per            : Numbers.Count;
      Nper, Pv, Fv   : Measured;
      W              : When_Kind;
      Corr           : Correlation := Meas.No_Correlation)
      return Measured_Result;
end Ricemath_Finite_Math.Payment_Parts;
