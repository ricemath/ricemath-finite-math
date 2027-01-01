with Ricemath_Finite_Math.Amortization;
with Ricemath_Finite_Math.Annuity;
with Ricemath_Finite_Math.Daycount;
with Ricemath_Finite_Math.Numeric;

generic
   type Real is digits <>;
package Ricemath_Finite_Math.Whole_Task with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Loans is new Ricemath_Finite_Math.Amortization (Real);
   package Annuities is new Ricemath_Finite_Math.Annuity (Real);
   package Dates is new Ricemath_Finite_Math.Daycount (Real);
   package Numbers is new Ricemath_Finite_Math.Numeric (Real);
   subtype Count is Loans.Count;
   subtype Date is Dates.Date;

   type Summary_Result is record
      Payment, Total_Paid, Total_Interest : Real := 0.0;
      First_Interest, First_Principal     : Real := 0.0;
      Last_Payment                        : Date;
      Schedule                            : Loans.Schedule_State;
      Err                                 : Error;
   end record;

   type Loan_Terms is record
      Principal, Rate_Percent_Per_Year : Real := 0.0;
      Payments_Per_Year                : Count := 12;
      Payments                         : Count := 1;
      Fees                             : Real := 0.0;
   end record;
   type Cheaper is (First, Second, Equal);
   type Comparison_Result is record
      Payment_A, Payment_B, Total_Cost_A, Total_Cost_B : Real := 0.0;
      Payment_Difference, Cost_Difference              : Real := 0.0;
      Cheaper_Loan                                     : Cheaper := Equal;
      Err                                              : Error;
   end record;
   type Extra_Result is record
      Payment, Interest_Before, Interest_After : Real := 0.0;
      Interest_Saved, Last_Payment_Amount      : Real := 0.0;
      Payments_Before, Payments_After          : Count := 0;
      Payments_Saved                           : Count := 0;
      Err                                      : Error;
   end record;
   type Goal_Result is record
      Deposit, Total_Deposits, Value_Of_Start : Real := 0.0;
      Interest_Earned                         : Real := 0.0;
      Reached_Without_Deposits                : Boolean := False;
      Err                                     : Error;
   end record;

   --  Money uses one currency, without rounding. Nominal percent is 0..1000;
   --  frequency is 1, 2, 3, 4, 6, 12, 26 or 52 and count is 1..10000.
   --  Invalid_Input names the field; No_Value reports a nonfinite result.
   --  Summary dates use calendar months, or 14/7 days for 26/52 payments.
   function Loan_Summary
     (Principal, Rate_Percent_Per_Year : Real;
      Payments_Per_Year, Payments      : Count;
      First_Payment                    : Date) return Summary_Result;
   --  Total cost includes nonnegative fees; differences are B minus A.
   function Loan_Compare (A, B : Loan_Terms) return Comparison_Result;
   --  Extra_Payment is nonnegative; at most Payments periods are visited.
   function Extra_Payment_Effect
     (Principal, Rate_Percent_Per_Year : Real;
      Payments_Per_Year, Payments      : Count;
      Extra_Payment                    : Real) return Extra_Result;
   --  Target > 0, Start_Balance >= 0. Deposit is zero if start alone suffices.
   function Savings_Goal
     (Target, Start_Balance, Rate_Percent_Per_Year : Real;
      Deposits_Per_Year, Deposits                  : Count;
      W                                            : When_Kind :=
        End_Of_Period) return Goal_Result;
end Ricemath_Finite_Math.Whole_Task;
