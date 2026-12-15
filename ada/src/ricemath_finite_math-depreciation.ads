with Ricemath_Finite_Math.Numeric;

generic
   type Real is digits <>;
package Ricemath_Finite_Math.Depreciation with
    SPARK_Mode => Off --  Float arithmetic is outside SPARK.
is
   package Numbers is new Ricemath_Finite_Math.Numeric (Real);
   subtype Scalar_Result is Numbers.Scalar_Result;
   subtype Count is Numbers.Count;
   --  All results are amounts per period, with cost and salvage in one currency.
   --  Each function: Invalid_Input for cost<=0, salvage outside 0..cost,
   --  nonfinite amounts, life=0 or period outside 1..life; No_Value on overflow.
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
end Ricemath_Finite_Math.Depreciation;
