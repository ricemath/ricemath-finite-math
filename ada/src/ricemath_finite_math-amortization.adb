with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Finite_Math.Solver;

package body Ricemath_Finite_Math.Amortization is
   package Roots is new Ricemath_Finite_Math.Solver (Real);
   function Exp_Minus_One (X : Real) return Real renames Roots.Expm1;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Finite (X : Real) return Boolean
   is (X >= Real'First and then X <= Real'Last);
   function Checked (X : Real) return Scalar_Result
   is (if Finite (X)
       then (X, (Kind => Ok))
       else
         (0.0,
          No_Value_Error
            ("the formula gives no finite value for these inputs")));
   function Loan (Rate : Real; Nper : Count; Principal : Real) return Error
   is (if not Finite (Rate) or else Rate <= -1.0
       then Invalid_Input_Error ("rate", "must be finite and greater than -1")
       elsif not Finite (Principal)
       then Invalid_Input_Error ("principal", "must be finite")
       elsif Nper = 0
       then Invalid_Input_Error ("nper", "is outside its range")
       else (Kind => Ok));
   --  Correct the rounding of 1+x before using the elementary logarithm.
   function Log_One_Plus (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      if U = 1.0 then
         return X;
      end if;
      return Math.Log (U) * (X / (U - 1.0));
   end Log_One_Plus;
   function Payment (Rate : Real; Nper : Count; Principal : Real) return Real
   is
      X : Real;
   begin
      if Rate = 0.0 then
         return Principal / Real (Nper);
      end if;
      X := Real (Nper) * Log_One_Plus (Rate);
      if Rate > 0.0 then
         return Principal * (Rate / (-Exp_Minus_One (-X)));
      end if;
      return Principal * (Math.Exp (X) * (Rate / Exp_Minus_One (X)));
   end Payment;
   function Balance
     (Rate : Real; Nper : Count; Principal : Real; K : Count) return Real
   is
      N            : constant Real := Real (Nper);
      Left         : constant Real := Real (Nper - K);
      Log_R, Ratio : Real;
   begin
      if K = Nper then
         return 0.0;
      elsif K = 0 then
         return Principal;
      elsif Rate = 0.0 then
         return Principal * (Left / N);
      end if;
      Log_R := Log_One_Plus (Rate);
      if Rate > 0.0 then
         Ratio :=
           Exp_Minus_One (-(Left * Log_R)) / Exp_Minus_One (-(N * Log_R));
      else
         Ratio :=
           Math.Exp (Real (K) * Log_R)
           * (Exp_Minus_One (Left * Log_R) / Exp_Minus_One (N * Log_R));
      end if;
      return Principal * Ratio;
   end Balance;
   procedure Schedule
     (Rate      : Real;
      Nper      : Count;
      Principal : Real;
      State     : out Schedule_State;
      Err       : out Error)
   is
      R : Scalar_Result;
   begin
      State := (others => <>);
      Err := Loan (Rate, Nper, Principal);
      if Err.Kind /= Ok then
         return;
      end if;
      R := Checked (Payment (Rate, Nper, Principal));
      Err := R.Err;
      if Err.Kind /= Ok then
         return;
      end if;
      State := (Rate, Principal, R.Value, Nper, 0);
      R := Checked (Rate * Principal);
      Err := R.Err;
   end Schedule;
   procedure Next_Period
     (State     : in out Schedule_State;
      Item      : out Period;
      Has_Value : out Boolean)
   is
      Previous : Real;
   begin
      Item := (others => <>);
      Has_Value := State.Completed /= State.Nper;
      if not Has_Value then
         return;
      end if;
      Previous :=
        Balance (State.Rate, State.Nper, State.Principal, State.Completed);
      State.Completed := State.Completed + 1;
      Item.Number := State.Completed;
      Item.Interest := State.Rate * Previous;
      Item.Principal :=
        (if State.Completed = State.Nper
         then Previous
         else State.Payment - Item.Interest);
      Item.Payment :=
        (if State.Completed = State.Nper
         then Previous + Item.Interest
         else State.Payment);
      Item.Balance :=
        Balance (State.Rate, State.Nper, State.Principal, State.Completed);
   end Next_Period;
   function Remaining (State : Schedule_State) return Count
   is (State.Nper - State.Completed);
   function Balance_After
     (Rate : Real; Nper : Count; Principal : Real; K : Count)
      return Scalar_Result
   is
      E : constant Error := Loan (Rate, Nper, Principal);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      elsif K > Nper then
         return (0.0, Invalid_Input_Error ("k", "is outside its range"));
      end if;
      return Checked (Balance (Rate, Nper, Principal, K));
   end Balance_After;
   function Total
     (Rate : Real; Nper : Count; Principal : Real; Interest : Boolean)
      return Scalar_Result
   is
      E    : constant Error := Loan (Rate, Nper, Principal);
      Paid : Real;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      Paid := Real (Nper) * Payment (Rate, Nper, Principal);
      return Checked (if Interest then Paid - Principal else Paid);
   end Total;
   function Total_Interest
     (Rate : Real; Nper : Count; Principal : Real) return Scalar_Result
   is (Total (Rate, Nper, Principal, True));
   function Total_Paid
     (Rate : Real; Nper : Count; Principal : Real) return Scalar_Result
   is (Total (Rate, Nper, Principal, False));
end Ricemath_Finite_Math.Amortization;
