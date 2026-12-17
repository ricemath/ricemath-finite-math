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
end Ricemath_Finite_Math.Interest;
