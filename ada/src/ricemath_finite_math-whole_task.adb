with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Finite_Math.Whole_Task is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   use type Count;
   use Numbers;

   function Percent_Check (X : Real) return Error
   is (if Finite (X) and then X >= 0.0 and then X <= 1000.0
       then (Kind => Ok)
       else
         Invalid_Input_Error
           ("rate_percent_per_year", "a finite percent from 0 to 1000"));

   function Frequency_Check (Name : String; N : Count) return Error
   is (if N in 1 | 2 | 3 | 4 | 6 | 12 | 26 | 52
       then (Kind => Ok)
       else Invalid_Input_Error (Name, "one of 1, 2, 3, 4, 6, 12, 26, 52"));

   procedure Loan_Core
     (Principal, Percent  : Real;
      Frequency, Payments : Count;
      Rate                : out Real;
      State               : out Loans.Schedule_State;
      Err                 : out Error) is
   begin
      Rate := 0.0;
      declare
         Empty_State : Loans.Schedule_State;
      begin
         State := Empty_State;
      end;
      Err :=
        Bound_Check ("principal", Principal, True)
        and Percent_Check (Percent)
        and Frequency_Check ("payments_per_year", Frequency)
        and Count_Check ("payments", Numbers.Count (Payments), 10_000);
      if Err.Kind = Ok then
         Rate := Percent / 100.0 / Real (Frequency);
         Loans.Schedule (Rate, Payments, Principal, State, Err);
      end if;
   end Loan_Core;

   function Month_Length (Year : Integer; Month : Natural) return Natural
   is (case Month is
         when 2              => (if Dates.Is_Leap_Year (Year) then 29 else 28),
         when 4 | 6 | 9 | 11 => 30,
         when others         => 31);

   procedure Last_Date
     (Start             : Date;
      Frequency, Offset : Count;
      Last              : out Date;
      Err               : out Error)
   is
      Index : Long_Long_Integer;
      Left  : Natural;
   begin
      Last := Start;
      Err := (Kind => Ok);
      if Frequency in 26 | 52 then
         Left := Natural (Offset) * (if Frequency = 26 then 14 else 7);
         while Left > 0 loop
            if Left <= Month_Length (Last.Year, Last.Month) - Last.Day then
               Last.Day := Last.Day + Left;
               Left := 0;
            else
               Left :=
                 Left - (Month_Length (Last.Year, Last.Month) - Last.Day + 1);
               Last.Day := 1;
               if Last.Month = 12 then
                  Last.Year := Last.Year + 1;
                  Last.Month := 1;
               else
                  Last.Month := Last.Month + 1;
               end if;
            end if;
         end loop;
      else
         Index :=
           Long_Long_Integer (Start.Year)
           * 12
           + Long_Long_Integer (Start.Month - 1)
           + Long_Long_Integer (Offset) * Long_Long_Integer (12 / Frequency);
         Last.Year := Integer (Index / 12);
         Last.Month := Natural (Index mod 12) + 1;
         Last.Day :=
           Natural'Min (Start.Day, Month_Length (Last.Year, Last.Month));
      end if;
      if Last.Year > 9999 then
         Err :=
           Invalid_Input_Error ("date", "the last payment is after year 9999");
      end if;
   end Last_Date;

   function Loan_Summary
     (Principal, Rate_Percent_Per_Year : Real;
      Payments_Per_Year, Payments      : Count;
      First_Payment                    : Date) return Summary_Result
   is
      R              : Summary_Result;
      Rate           : Real;
      State          : Loans.Schedule_State;
      Item           : Loans.Period;
      Has_Value      : Boolean;
      Paid, Interest : Loans.Scalar_Result;
   begin
      R.Err := Dates.Days_Between (First_Payment, First_Payment).Err;
      if R.Err.Kind /= Ok then
         return R;
      end if;
      Loan_Core
        (Principal,
         Rate_Percent_Per_Year,
         Payments_Per_Year,
         Payments,
         Rate,
         State,
         R.Err);
      if R.Err.Kind /= Ok then
         return R;
      end if;
      R.Schedule := State;
      Loans.Next_Period (State, Item, Has_Value);
      Paid := Loans.Total_Paid (Rate, Payments, Principal);
      Interest := Loans.Total_Interest (Rate, Payments, Principal);
      R.Err := Paid.Err and Interest.Err;
      if R.Err.Kind /= Ok then
         return R;
      end if;
      R.Payment := Item.Payment;
      R.First_Interest := Item.Interest;
      R.First_Principal := Item.Principal;
      R.Total_Paid := Paid.Value;
      R.Total_Interest := Interest.Value;
      Last_Date
        (First_Payment,
         Payments_Per_Year,
         Payments - 1,
         R.Last_Payment,
         R.Err);
      return R;
   exception
      when Constraint_Error =>
         R.Err :=
           No_Value_Error
             ("the formula gives no finite value for these inputs");
         return R;
   end Loan_Summary;

   procedure Cost_Of
     (Terms : Loan_Terms; Payment, Cost : out Real; Err : out Error)
   is
      Rate      : Real;
      State     : Loans.Schedule_State;
      Item      : Loans.Period;
      Has_Value : Boolean;
      Paid      : Loans.Scalar_Result;
   begin
      Payment := 0.0;
      Cost := 0.0;
      Err := Bound_Check ("fees", Terms.Fees);
      if Err.Kind /= Ok then
         return;
      end if;
      Loan_Core
        (Terms.Principal,
         Terms.Rate_Percent_Per_Year,
         Terms.Payments_Per_Year,
         Terms.Payments,
         Rate,
         State,
         Err);
      if Err.Kind /= Ok then
         return;
      end if;
      Loans.Next_Period (State, Item, Has_Value);
      Paid := Loans.Total_Paid (Rate, Terms.Payments, Terms.Principal);
      Err := Paid.Err;
      if Err.Kind = Ok then
         Payment := Item.Payment;
         Cost := Paid.Value + Terms.Fees;
         Err := Checked (Cost).Err;
      end if;
   end Cost_Of;

   function Loan_Compare (A, B : Loan_Terms) return Comparison_Result is
      R : Comparison_Result;
   begin
      Cost_Of (A, R.Payment_A, R.Total_Cost_A, R.Err);
      if R.Err.Kind /= Ok then
         return R;
      end if;
      Cost_Of (B, R.Payment_B, R.Total_Cost_B, R.Err);
      if R.Err.Kind /= Ok then
         return R;
      end if;
      R.Payment_Difference := R.Payment_B - R.Payment_A;
      R.Cost_Difference := R.Total_Cost_B - R.Total_Cost_A;
      R.Cheaper_Loan :=
        (if R.Total_Cost_A < R.Total_Cost_B
         then First
         elsif R.Total_Cost_B < R.Total_Cost_A
         then Second
         else Equal);
      R.Err :=
        Checked (R.Payment_Difference).Err and Checked (R.Cost_Difference).Err;
      return R;
   exception
      when Constraint_Error =>
         R.Err :=
           No_Value_Error
             ("the formula gives no finite value for these inputs");
         return R;
   end Loan_Compare;

   function Extra_Payment_Effect
     (Principal, Rate_Percent_Per_Year : Real;
      Payments_Per_Year, Payments      : Count;
      Extra_Payment                    : Real) return Extra_Result
   is
      R                                 : Extra_Result;
      Rate, Balance, Pay, Interest, Due : Real;
      State                             : Loans.Schedule_State;
      Item                              : Loans.Period;
      Has_Value                         : Boolean;
      Before                            : Loans.Scalar_Result;
   begin
      R.Err := Bound_Check ("extra_payment", Extra_Payment);
      if R.Err.Kind /= Ok then
         return R;
      end if;
      Loan_Core
        (Principal,
         Rate_Percent_Per_Year,
         Payments_Per_Year,
         Payments,
         Rate,
         State,
         R.Err);
      if R.Err.Kind /= Ok then
         return R;
      end if;
      Loans.Next_Period (State, Item, Has_Value);
      Before := Loans.Total_Interest (Rate, Payments, Principal);
      Pay := Item.Payment + Extra_Payment;
      R.Err := Before.Err and Checked (Pay).Err;
      if R.Err.Kind /= Ok then
         return R;
      end if;
      R.Payment := Item.Payment;
      R.Interest_Before := Before.Value;
      R.Payments_Before := Payments;
      Balance := Principal;
      for K in Count range 1 .. Payments loop
         Interest := Balance * Rate;
         R.Interest_After := R.Interest_After + Interest;
         Due := Balance + Interest;
         if K = Payments or else Due <= Pay then
            R.Payments_After := K;
            R.Last_Payment_Amount := Due;
            exit;
         end if;
         Balance := Due - Pay;
      end loop;
      R.Payments_Saved := Payments - R.Payments_After;
      R.Interest_Saved := R.Interest_Before - R.Interest_After;
      R.Err :=
        Checked (R.Interest_After).Err
        and Checked (R.Interest_Saved).Err
        and Checked (R.Last_Payment_Amount).Err;
      return R;
   exception
      when Constraint_Error =>
         R.Err :=
           No_Value_Error
             ("the formula gives no finite value for these inputs");
         return R;
   end Extra_Payment_Effect;

   function Savings_Goal
     (Target, Start_Balance, Rate_Percent_Per_Year : Real;
      Deposits_Per_Year, Deposits                  : Count;
      W                                            : When_Kind :=
        End_Of_Period) return Goal_Result
   is
      R            : Goal_Result;
      Rate, Needed : Real;
      Deposit      : Annuities.Scalar_Result;
   begin
      R.Err :=
        Bound_Check ("target", Target, True)
        and Bound_Check ("start_balance", Start_Balance)
        and Percent_Check (Rate_Percent_Per_Year)
        and Frequency_Check ("deposits_per_year", Deposits_Per_Year)
        and Count_Check ("deposits", Numbers.Count (Deposits), 10_000);
      if R.Err.Kind /= Ok then
         return R;
      end if;
      Rate := Rate_Percent_Per_Year / 100.0 / Real (Deposits_Per_Year);
      R.Value_Of_Start :=
        Start_Balance * Math.Exp (Real (Deposits) * Log_One_Plus (Rate));
      R.Err := Checked (R.Value_Of_Start).Err;
      if R.Err.Kind /= Ok then
         return R;
      end if;
      Needed := Target - R.Value_Of_Start;
      R.Reached_Without_Deposits := Needed <= 0.0;
      if R.Reached_Without_Deposits then
         R.Interest_Earned := R.Value_Of_Start - Start_Balance;
      else
         Deposit :=
           Annuities.Sinking_Fund_Payment (Rate, Real (Deposits), Needed, W);
         R.Err := Deposit.Err;
         if R.Err.Kind /= Ok then
            return R;
         end if;
         R.Deposit := Deposit.Value;
         R.Total_Deposits := R.Deposit * Real (Deposits);
         R.Interest_Earned := Target - Start_Balance - R.Total_Deposits;
      end if;
      R.Err :=
        Checked (R.Total_Deposits).Err and Checked (R.Interest_Earned).Err;
      return R;
   exception
      when Constraint_Error =>
         R.Err :=
           No_Value_Error
             ("the formula gives no finite value for these inputs");
         return R;
   end Savings_Goal;
end Ricemath_Finite_Math.Whole_Task;
