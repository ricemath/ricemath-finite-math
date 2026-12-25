with Ricemath_Finite_Math.Measured;
with Ricemath_Finite_Math.Numeric;

generic
   type Real is digits <>;
package Ricemath_Finite_Math.Depreciation with
    SPARK_Mode => Off --  Float arithmetic is outside SPARK.
is
   package Numbers is new Ricemath_Finite_Math.Numeric (Real);
   subtype Scalar_Result is Numbers.Scalar_Result;
   subtype Count is Numbers.Count;
   package Meas is new Ricemath_Finite_Math.Measured (Real);
   subtype Measured is Meas.Measured;
   subtype Measured_Result is Meas.Measured_Result;
   subtype Correlation is Meas.Correlation;
   --  Results are amounts per period; cost and salvage use one currency.
   --  Each function: Invalid_Input for cost<=0, salvage outside 0..cost,
   --  nonfinite data, life=0 or period outside 1..life; No_Value on overflow.
   --  (Cost-Salvage)/Life; constant expense in each period.
   function Straight_Line
     (Cost, Salvage : Real; Life : Count) return Scalar_Result;
   --  Cost*exp((Period-1)*x)*(-expm1(x)), x=log(Salvage/Cost)/Life.
   --  Zero salvage writes off cost in period 1; equal amounts give zero.
   function Declining_Balance
     (Cost, Salvage : Real; Life, Period : Count) return Scalar_Result;
   --  Repeat min(Book*2/Life, Book-Salvage); no straight-line switch.
   function Double_Declining_Balance
     (Cost, Salvage : Real; Life, Period : Count) return Scalar_Result;
   --  (Cost-Salvage)*((Life-Period+1)/Life)*(2/(Life+1)).
   function Sum_Of_Years_Digits
     (Cost, Salvage : Real; Life, Period : Count) return Scalar_Result;
   --  Measured overloads: same names and argument order, Cost and Salvage
   --  Measured; Corr is optional. Plain calls are unchanged. Declining_Balance
   --  with Salvage = 0 and Life > 1 has an infinite slope in Salvage: an
   --  uncertain Salvage gives the Unavailable note.
   function Straight_Line
     (Cost, Salvage : Measured;
      Life          : Count;
      Corr          : Correlation := Meas.No_Correlation)
      return Measured_Result;
   function Declining_Balance
     (Cost, Salvage : Measured;
      Life, Period  : Count;
      Corr          : Correlation := Meas.No_Correlation)
      return Measured_Result;
   --  Double_Declining_Balance: the slope is the one of the regime (uncapped,
   --  capped, exhausted); near a seam the regime with the largest variance
   --  is used and the near_limit note names salvage.
   function Double_Declining_Balance
     (Cost, Salvage : Measured;
      Life, Period  : Count;
      Corr          : Correlation := Meas.No_Correlation)
      return Measured_Result;
   function Sum_Of_Years_Digits
     (Cost, Salvage : Measured;
      Life, Period  : Count;
      Corr          : Correlation := Meas.No_Correlation)
      return Measured_Result;
end Ricemath_Finite_Math.Depreciation;
