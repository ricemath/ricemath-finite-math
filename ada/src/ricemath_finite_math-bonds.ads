with Ricemath_Finite_Math.Numeric;

generic
   type Real is digits <>;
package Ricemath_Finite_Math.Bonds with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Numbers is new Ricemath_Finite_Math.Numeric (Real);
   subtype Scalar_Result is Numbers.Scalar_Result;
   subtype Count is Numbers.Count;

   type Bond is record
      Face                 : Real := 0.0;  --  greater than 0
      Coupon_Rate          : Real := 0.0;  --  a year, at least 0
      Frequency            : Count := 1;   --  coupons a year, at least 1
      Periods              : Count := 1;   --  coupons left, at least 1
      Redemption           : Real := 0.0;  --  with the last coupon, >= 0
      Next_Coupon_Fraction : Real := 1.0;  --  0 < w <= 1
   end record;

   type Price_Result is record
      Dirty, Accrued, Clean : Real := 0.0;
      Err                   : Error;
   end record;

   type Duration_Result is record
      Macaulay, Modified, Convexity, Price_Change_1bp : Real := 0.0;
      Err                                             : Error;
   end record;

   --  Yield_Rate is a year rate compounded Frequency times a year.
   --  Invalid_Input: a bad bond field, a yield that is not finite or is
   --  at most -Frequency. No_Value: a result that is not finite.
   function Bond_Price (B : Bond; Yield_Rate : Real) return Price_Result;

   --  The yield that gives Dirty_Price. Invalid_Input: bad bond, price <= 0,
   --  or no cash flow. No_Solution: no yield gives the price.
   function Bond_Yield (Dirty_Price : Real; B : Bond) return Scalar_Result;

   --  Macaulay and modified duration (years), convexity, and the first order
   --  price change for a rise of 1 basis point (-modified * price * 0.0001).
   function Bond_Duration (B : Bond; Yield_Rate : Real) return Duration_Result;

   --  Face * (1 + Yield_Rate / Frequency) ** (-Frequency * Years).
   function Zero_Coupon_Price
     (Face, Yield_Rate : Real; Frequency : Count; Years : Real)
      return Scalar_Result;

   --  Frequency * ((Face / Price) ** (1 / (Frequency * Years)) - 1).
   function Zero_Coupon_Yield
     (Price, Face : Real; Frequency : Count; Years : Real)
      return Scalar_Result;
end Ricemath_Finite_Math.Bonds;
