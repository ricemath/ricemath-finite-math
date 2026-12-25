with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Finite_Math.Solver;

package body Ricemath_Finite_Math.Amortization is
   package Roots is new Ricemath_Finite_Math.Solver (Real);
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
   --  Correct the rounding of 1+x before the elementary logarithm.
   function Log_One_Plus (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      return (if U = 1.0 then X else Math.Log (U) * (X / (U - 1.0)));
   end Log_One_Plus;
   function Payment (Rate : Real; Nper : Count; Principal : Real) return Real
   is
      X : constant Real :=
        (if Rate = 0.0 then 0.0 else Real (Nper) * Log_One_Plus (Rate));
   begin
      return
        (if Rate = 0.0
         then Principal / Real (Nper)
         elsif Rate > 0.0
         then Principal * (Rate / (-Roots.Expm1 (-X)))
         else Principal * (Math.Exp (X) * (Rate / Roots.Expm1 (X))));
   end Payment;
   function Balance
     (Rate : Real; Nper : Count; Principal : Real; K : Count) return Real
   is
      N     : constant Real := Real (Nper);
      Left  : constant Real := Real (Nper - K);
      Log_R : constant Real :=
        (if K = 0 or else K = Nper or else Rate = 0.0
         then 0.0
         else Log_One_Plus (Rate));
   begin
      return
        (if K = Nper
         then 0.0
         elsif K = 0
         then Principal
         elsif Rate = 0.0
         then Principal * (Left / N)
         elsif Rate > 0.0
         then
           Principal
           * (Roots.Expm1 (-(Left * Log_R)) / Roots.Expm1 (-(N * Log_R)))
         else
           Principal
           * (Math.Exp (Real (K) * Log_R)
              * (Roots.Expm1 (Left * Log_R) / Roots.Expm1 (N * Log_R))));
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
      if Err.Kind = Ok then
         R := Checked (Payment (Rate, Nper, Principal));
         Err := R.Err;
         if Err.Kind = Ok then
            State := (Rate, Principal, R.Value, Nper, 0);
            R := Checked (Rate * Principal);
            Err := R.Err;
         end if;
      end if;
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
      if Has_Value then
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
      end if;
   end Next_Period;
   function Remaining (State : Schedule_State) return Count
   is (State.Nper - State.Completed);
   function Balance_After
     (Rate : Real; Nper : Count; Principal : Real; K : Count)
      return Scalar_Result
   is
      E : constant Error := Loan (Rate, Nper, Principal);
   begin
      return
        (if E.Kind /= Ok
         then (0.0, E)
         elsif K > Nper
         then (0.0, Invalid_Input_Error ("k", "is outside its range"))
         else Checked (Balance (Rate, Nper, Principal, K)));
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
   Inf : constant Real := Real'Last;
   function Zero_Corner (X : Measured) return String
   is (if X.Std_Dev > 0.0 and then abs X.Value <= 2.0 * X.Std_Dev
       then "rate"
       else "");
   function Loan_Propagate
     (Rate, Principal : Measured;
      Plain           : Scalar_Result;
      G               : Meas.Real_Array;
      Corr            : Correlation) return Measured_Result
   is (Meas.Propagate
         ("rate,principal",
          [Rate, Principal],
          [-1.0, -Inf],
          [Inf, Inf],
          Plain.Value,
          Plain.Err,
          G,
          Corr,
          [True, False],
          Zero_Corner (Rate)));
   function Balance_After
     (Rate      : Measured;
      Nper      : Count;
      Principal : Measured;
      K         : Count;
      Corr      : Correlation := Meas.No_Correlation)
      return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Balance_After (Rate.Value, Nper, Principal.Value, K);
      G     : Meas.Real_Array (1 .. 2) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         declare
            First : constant Meas.Series :=
              Meas.Accumulation (Rate.Value, Real (K));
            Total : constant Meas.Series :=
              Meas.Accumulation (Rate.Value, Real (Nper));
         begin
            G :=
              [-Principal.Value
               * (First.D_Rate * Total.Sum - First.Sum * Total.D_Rate)
               / (Total.Sum * Total.Sum),
               1.0 - First.Sum / Total.Sum];
         end;
      end if;
      return Loan_Propagate (Rate, Principal, Plain, G, Corr);
   end Balance_After;
   function Total_Propagate
     (Rate      : Measured;
      Nper      : Count;
      Principal : Measured;
      Plain     : Scalar_Result;
      Minus     : Real;
      Corr      : Correlation) return Measured_Result
   is
      G : Meas.Real_Array (1 .. 2) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         declare
            N : constant Real := Real (Nper);
            A : constant Meas.Series := Meas.Ordinary (Rate.Value, N);
         begin
            G :=
              [-N * Principal.Value * A.D_Rate / (A.Sum * A.Sum),
               N / A.Sum - Minus];
         end;
      end if;
      return Loan_Propagate (Rate, Principal, Plain, G, Corr);
   end Total_Propagate;
   function Total_Interest
     (Rate      : Measured;
      Nper      : Count;
      Principal : Measured;
      Corr      : Correlation := Meas.No_Correlation)
      return Measured_Result
   is (Total_Propagate
         (Rate,
          Nper,
          Principal,
          Total_Interest (Rate.Value, Nper, Principal.Value),
          1.0,
          Corr));
   function Total_Paid
     (Rate      : Measured;
      Nper      : Count;
      Principal : Measured;
      Corr      : Correlation := Meas.No_Correlation)
      return Measured_Result
   is (Total_Propagate
         (Rate,
          Nper,
          Principal,
          Total_Paid (Rate.Value, Nper, Principal.Value),
          0.0,
          Corr));
end Ricemath_Finite_Math.Amortization;
