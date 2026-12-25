with Ricemath_Finite_Math.Numeric;

generic
   type Real is digits <>;
package Ricemath_Finite_Math.Daycount with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Numbers is new Ricemath_Finite_Math.Numeric (Real);
   subtype Count is Numbers.Count;

   type Date is record
      Year  : Integer := 1;  --  1 to 9999
      Month : Natural := 1;  --  1 to 12
      Day   : Natural := 1;  --  1 to the length of the month
   end record;

   type Convention is
     (Thirty_360_Bond_Basis,
      Thirty_360_European,
      Actual_360,
      Actual_365_Fixed,
      Actual_364,
      Actual_Actual_Isda,
      Actual_Actual_Icma);

   type Icma_Period is record
      Present     : Boolean := False;
      Next_Coupon : Date;
      Frequency   : Count := 1;
   end record;
   --  Only Actual_Actual_Icma reads it. Set Present to True.

   No_Icma : constant Icma_Period := (Present => False, others => <>);

   type Days_Result is record
      Days : Long_Long_Integer := 0;
      Err  : Error;
   end record;

   type Factor_Result is record
      Numerator   : Long_Long_Integer := 0;
      Denominator : Long_Long_Integer := 1;
      Factor      : Real := 0.0;
      Err         : Error;
   end record;

   function Is_Leap_Year (Year : Integer) return Boolean;
   --  Gregorian rule.

   --  Whole days from Start to End_Date; negative when End_Date is earlier.
   --  Invalid_Input for a date outside year 1 to 9999 or not in the calendar.
   function Days_Between (Start, End_Date : Date) return Days_Result;

   --  The fraction Numerator / Denominator and its float value. End_Date must
   --  not be before Start. For Actual_Actual_Isda the fraction is
   --  (common * 366 + leap * 365) / (365 * 366); for Actual_Actual_Icma it is
   --  days / (Frequency * days(Start, Next_Coupon)).
   function Day_Count_Factor
     (Start, End_Date : Date;
      Method          : Convention;
      Icma            : Icma_Period := No_Icma) return Factor_Result;
end Ricemath_Finite_Math.Daycount;
