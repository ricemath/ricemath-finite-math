with Ricemath_Finite_Math.Numeric;

generic
   type Real is digits <>;
package Ricemath_Finite_Math.Dated with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Numbers is new Ricemath_Finite_Math.Numeric (Real);
   subtype Scalar_Result is Numbers.Scalar_Result;
   type Vector is array (Positive range <>) of Real;
   type Day_Vector is array (Positive range <>) of Long_Long_Integer;
   --  Day numbers are whole days in one scale; only the differences count.

   type Uncertain_Result is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
      Err     : Error;
   end record;
   --  Value and Std_Dev hold the result when Err.Kind = Ok.

   function Npv_Dated
     (Rate : Real; Amounts, Times : Vector) return Scalar_Result;
   --  Sum Amounts(i) * (1 + Rate)**(-Times(i)); Times are in years, >= 0.
   --  Invalid_Input: rate, amounts, times; Length_Mismatch: times;
   --  No_Value: nonfinite sum.

   function Irr_Dated (Amounts, Times : Vector) return Scalar_Result;
   --  The rate where Npv_Dated is 0, nearest to 0.
   --  Invalid_Input: no flow above 0 or none below 0; No_Solution: no rate.

   function Xnpv_With
     (Rate : Real; Amounts : Vector; Days : Day_Vector; Year_Days : Real)
      return Scalar_Result;
   --  Times are (Days(i) - Days(1)) / Year_Days. A day before the first day
   --  is an Invalid_Input error (name day_numbers).

   function Xnpv
     (Rate : Real; Amounts : Vector; Days : Day_Vector) return Scalar_Result;
   --  Xnpv_With with a year of 365 days (the spreadsheet function XNPV).

   function Xirr
     (Amounts : Vector; Days : Day_Vector; Guess : Real) return Scalar_Result;
   --  The rate where Xnpv is 0, nearest to Guess (0.1 is usual).
   --  No_Solution "no rate found" when no change of sign is found.

   procedure Xirr_All
     (Amounts : Vector;
      Days    : Day_Vector;
      Low     : Real;
      High    : Real;
      Roots   : out Vector;
      Count   : out Natural;
      Err     : out Error);
   --  All rates between Low and High (-0.999999 <= Low < High <= 1e6) into
   --  Roots (1 .. Count). Length_Mismatch (name out) when Roots is too short.

   function Xnpv_U
     (Rate, Rate_Std_Dev       : Real;
      Amounts, Amount_Std_Devs : Vector;
      Days                     : Day_Vector) return Uncertain_Result;
   --  Xnpv and its standard deviation (first order, independent inputs).

   function Xirr_U
     (Amounts, Amount_Std_Devs : Vector; Days : Day_Vector; Guess : Real)
      return Uncertain_Result;
   --  Xirr and its standard deviation (first order, independent inputs).

end Ricemath_Finite_Math.Dated;
