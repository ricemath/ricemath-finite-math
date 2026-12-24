with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Finite_Math.Solver;

package body Ricemath_Finite_Math.Interest is
   use Numbers;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Stable is new Ricemath_Finite_Math.Solver (Real);
   function Simple_Interest (Principal, Rate, Time : Real) return Scalar_Result
   is
      E : constant Error :=
        Finite_Check ("principal", Principal)
        and Finite_Check ("rate", Rate)
        and Bound_Check ("time", Time);
   begin
      return
        (if E.Kind /= Ok then (0.0, E) else Checked (Principal * Rate * Time));
   end Simple_Interest;
   function Compound_Amount
     (Principal, Annual_Rate : Real; Periods_Per_Year : Count; Years : Real)
      return Scalar_Result
   is
      E : Error :=
        Finite_Check ("principal", Principal)
        and Finite_Check ("annual_rate", Annual_Rate)
        and Count_Check ("periods_per_year", Periods_Per_Year)
        and Bound_Check ("years", Years);
      M : constant Real := Real (Periods_Per_Year);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      E := Rate_Check ("annual_rate", Annual_Rate / M);
      return
        (if E.Kind /= Ok
         then (0.0, E)
         else
           Checked
             (Principal
              * Math.Exp (M * Years * Log_One_Plus (Annual_Rate / M))));
   end Compound_Amount;
   function Continuous_Amount
     (Principal, Annual_Rate, Years : Real) return Scalar_Result
   is
      E : constant Error :=
        Finite_Check ("principal", Principal)
        and Finite_Check ("annual_rate", Annual_Rate)
        and Bound_Check ("years", Years);
   begin
      return
        (if E.Kind /= Ok
         then (0.0, E)
         else Checked (Principal * Math.Exp (Annual_Rate * Years)));
   end Continuous_Amount;
   function Effective_Rate
     (Nominal_Rate : Real; Periods_Per_Year : Count) return Scalar_Result
   is
      E : Error :=
        Finite_Check ("nominal_rate", Nominal_Rate)
        and Count_Check ("periods_per_year", Periods_Per_Year);
      M : constant Real := Real (Periods_Per_Year);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      E := Rate_Check ("nominal_rate", Nominal_Rate / M);
      return
        (if E.Kind /= Ok
         then (0.0, E)
         else Checked (Stable.Expm1 (M * Log_One_Plus (Nominal_Rate / M))));
   end Effective_Rate;
   function Nominal_Rate
     (Effective_Rate : Real; Periods_Per_Year : Count) return Scalar_Result
   is
      E : constant Error :=
        Rate_Check ("effective_rate", Effective_Rate)
        and Count_Check ("periods_per_year", Periods_Per_Year);
      M : constant Real := Real (Periods_Per_Year);
   begin
      return
        (if E.Kind /= Ok
         then (0.0, E)
         else Checked (M * Stable.Expm1 (Log_One_Plus (Effective_Rate) / M)));
   end Nominal_Rate;
   function Time_To_Multiple (Rate, Multiple : Real) return Scalar_Result is
      E : constant Error :=
        Rate_Check ("rate", Rate) and Bound_Check ("multiple", Multiple, True);
   begin
      return
        (if E.Kind /= Ok
         then (0.0, E)
         else Checked (Log (Multiple) / Log_One_Plus (Rate)));
   end Time_To_Multiple;
   Inf : constant Real := Real'Last;
   function Simple_Interest
     (Principal, Rate, Time : Measured;
      Corr                  : Correlation := Meas.No_Correlation)
      return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Simple_Interest (Principal.Value, Rate.Value, Time.Value);
      G     : Meas.Real_Array (1 .. 3) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         G :=
           [Rate.Value * Time.Value,
            Principal.Value * Time.Value,
            Principal.Value * Rate.Value];
      end if;
      return
        Meas.Propagate
          ("principal,rate,time",
           [Principal, Rate, Time],
           [-Inf, -Inf, 0.0],
           [Inf, Inf, Inf],
           Plain.Value,
           Plain.Err,
           G,
           Corr);
   end Simple_Interest;
   function Compound_Amount
     (Principal, Annual_Rate : Measured;
      Periods_Per_Year       : Count;
      Years                  : Measured;
      Corr                   : Correlation := Meas.No_Correlation)
      return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Compound_Amount
          (Principal.Value, Annual_Rate.Value, Periods_Per_Year, Years.Value);
      M     : constant Real := Real (Periods_Per_Year);
      G     : Meas.Real_Array (1 .. 3) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         declare
            Growth : constant Real :=
              Math.Exp
                (M * Years.Value * Log_One_Plus (Annual_Rate.Value / M));
         begin
            G :=
              [Growth,
               Principal.Value
               * Growth
               * Years.Value
               / (1.0 + Annual_Rate.Value / M),
               Principal.Value
               * Growth
               * M
               * Log_One_Plus (Annual_Rate.Value / M)];
         end;
      end if;
      return
        Meas.Propagate
          ("principal,annual_rate,years",
           [Principal, Annual_Rate, Years],
           [-Inf, -M, 0.0],
           [Inf, Inf, Inf],
           Plain.Value,
           Plain.Err,
           G,
           Corr);
   end Compound_Amount;
   function Continuous_Amount
     (Principal, Annual_Rate, Years : Measured;
      Corr                          : Correlation := Meas.No_Correlation)
      return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Continuous_Amount (Principal.Value, Annual_Rate.Value, Years.Value);
      G     : Meas.Real_Array (1 .. 3) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         declare
            Growth : constant Real :=
              Math.Exp (Annual_Rate.Value * Years.Value);
         begin
            G :=
              [Growth,
               Principal.Value * Years.Value * Growth,
               Principal.Value * Annual_Rate.Value * Growth];
         end;
      end if;
      return
        Meas.Propagate
          ("principal,annual_rate,years",
           [Principal, Annual_Rate, Years],
           [-Inf, -Inf, 0.0],
           [Inf, Inf, Inf],
           Plain.Value,
           Plain.Err,
           G,
           Corr);
   end Continuous_Amount;
   function Effective_Rate
     (Nominal_Rate     : Measured;
      Periods_Per_Year : Count;
      Corr             : Correlation := Meas.No_Correlation)
      return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Effective_Rate (Nominal_Rate.Value, Periods_Per_Year);
      M     : constant Real := Real (Periods_Per_Year);
      G     : Meas.Real_Array (1 .. 1) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         G (1) := Math.Exp ((M - 1.0) * Log_One_Plus (Nominal_Rate.Value / M));
      end if;
      return
        Meas.Propagate
          ("nominal_rate",
           [Nominal_Rate],
           [-M],
           [Inf],
           Plain.Value,
           Plain.Err,
           G,
           Corr);
   end Effective_Rate;
   function Nominal_Rate
     (Effective_Rate   : Measured;
      Periods_Per_Year : Count;
      Corr             : Correlation := Meas.No_Correlation)
      return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Nominal_Rate (Effective_Rate.Value, Periods_Per_Year);
      M     : constant Real := Real (Periods_Per_Year);
      G     : Meas.Real_Array (1 .. 1) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         G (1) :=
           Math.Exp ((1.0 / M - 1.0) * Log_One_Plus (Effective_Rate.Value));
      end if;
      return
        Meas.Propagate
          ("effective_rate",
           [Effective_Rate],
           [-1.0],
           [Inf],
           Plain.Value,
           Plain.Err,
           G,
           Corr);
   end Nominal_Rate;
   function Time_To_Multiple
     (Rate, Multiple : Measured; Corr : Correlation := Meas.No_Correlation)
      return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Time_To_Multiple (Rate.Value, Multiple.Value);
      G     : Meas.Real_Array (1 .. 2) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         declare
            L : constant Real := Log_One_Plus (Rate.Value);
         begin
            G :=
              [-Log (Multiple.Value) / (L * L * (1.0 + Rate.Value)),
               1.0 / (Multiple.Value * L)];
         end;
      end if;
      return
        Meas.Propagate
          ("rate,multiple",
           [Rate, Multiple],
           [-1.0, 0.0],
           [Inf, Inf],
           Plain.Value,
           Plain.Err,
           G,
           Corr);
   end Time_To_Multiple;
end Ricemath_Finite_Math.Interest;
