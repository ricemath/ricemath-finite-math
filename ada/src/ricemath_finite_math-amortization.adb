with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Finite_Math.Amortization is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Finite (X : Real) return Boolean
   is (X >= Real'First and then X <= Real'Last);
   function Checked (X : Real) return Scalar_Result is
   begin
      if Finite (X) then
         return (X, (Kind => Ok));
      end if;
      return
        (0.0,
         No_Value_Error
           ("the formula gives no finite value for these inputs"));
   end Checked;
   function Loan (Rate : Real; Nper : Natural; Principal : Real) return Error
   is
   begin
      if not Finite (Rate) or else Rate <= -1.0 then
         return
           Invalid_Input_Error ("rate", "must be finite and greater than -1");
      elsif not Finite (Principal) then
         return Invalid_Input_Error ("principal", "must be finite");
      elsif Nper = 0 then
         return Invalid_Input_Error ("nper", "is outside its range");
      end if;
      return (Kind => Ok);
   end Loan;
   --  Correct the rounding of 1+x before using the elementary logarithm.
   function Log_One_Plus (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      if U = 1.0 then
         return X;
      end if;
      return Math.Log (U) * (X / (U - 1.0));
   end Log_One_Plus;
   --  Taylor terms avoid cancellation around zero, in the caller's type.
   function Exp_Minus_One (X : Real) return Real is
      Term : Real := X;
      Sum  : Real := X;
      Prev : Real;
   begin
      if abs X > 0.5 then
         return Math.Exp (X) - 1.0;
      end if;
      for I in 2 .. 64 loop
         Term := Term * (X / Real (I));
         Prev := Sum;
         Sum := Sum + Term;
         exit when Sum = Prev;
      end loop;
      return Sum;
   end Exp_Minus_One;
   function Payment (Rate : Real; Nper : Natural; Principal : Real) return Real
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
     (Rate : Real; Nper : Natural; Principal : Real; K : Natural) return Real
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
      Nper      : Natural;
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
   function Remaining (State : Schedule_State) return Natural
   is (State.Nper - State.Completed);
   function Balance_After
     (Rate : Real; Nper : Natural; Principal : Real; K : Natural)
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
   function Total_Interest
     (Rate : Real; Nper : Natural; Principal : Real) return Scalar_Result
   is
      E : constant Error := Loan (Rate, Nper, Principal);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      return
        Checked (Real (Nper) * Payment (Rate, Nper, Principal) - Principal);
   end Total_Interest;
   function Total_Paid
     (Rate : Real; Nper : Natural; Principal : Real) return Scalar_Result
   is
      E : constant Error := Loan (Rate, Nper, Principal);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      return Checked (Real (Nper) * Payment (Rate, Nper, Principal));
   end Total_Paid;
end Ricemath_Finite_Math.Amortization;
