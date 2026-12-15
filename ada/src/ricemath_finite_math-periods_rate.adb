with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Finite_Math.Solver;

package body Ricemath_Finite_Math.Periods_Rate is
   use Numbers;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Roots is new Ricemath_Finite_Math.Solver (Real);
   package Timing is new Ricemath_Finite_Math.Types (Real);

   function Nper
     (Rate, Payment, Present_Value, Future_Value : Real; W : When_Kind)
      return Scalar_Result
   is
      E : constant Error :=
        Rate_Check ("rate", Rate)
        and Finite_Check ("pmt", Payment)
        and Finite_Check ("pv", Present_Value)
        and Finite_Check ("fv", Future_Value);
      Denominator, Argument : Real;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      if Rate = 0.0 then
         return Checked (-(Future_Value + Present_Value) / Payment);
      end if;
      Denominator :=
        Payment * (1.0 + Rate * Timing.Factor (W)) + Present_Value * Rate;
      if Denominator = 0.0 then
         return
           (0.0,
            No_Value_Error ("the period formula has a zero denominator"));
      end if;
      Argument := -Rate * (Future_Value + Present_Value) / Denominator;
      if Argument <= -1.0 then
         return
           (0.0,
            No_Value_Error ("the period formula has no real logarithm"));
      end if;
      return Checked (Log_One_Plus (Argument) / Log_One_Plus (Rate));
   end Nper;

   function Rate
     (Nper, Payment, Present_Value, Future_Value : Real; W : When_Kind)
      return Scalar_Result
   is
      E : constant Error :=
        Bound_Check ("nper", Nper, True)
        and Finite_Check ("pmt", Payment)
        and Finite_Check ("pv", Present_Value)
        and Finite_Check ("fv", Future_Value);
      function Residual (R : Real) return Real is
         X       : constant Real := Nper * Log_One_Plus (R);
         Annuity : constant Real :=
           (if R = 0.0 then Nper else Roots.Expm1 (X) / R);
      begin
         return
           Future_Value
           + Present_Value * Math.Exp (X)
           + Payment * (1.0 + R * Timing.Factor (W)) * Annuity;
      end Residual;
      Root : Roots.Root_Result;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      Root := Roots.Nearest_Root (Residual'Unrestricted_Access);
      if Root.Err.Kind /= Ok then
         return
           (0.0,
            No_Solution_Error
              ("the equation has no sign change on the search grid"));
      end if;
      return Checked (Root.Value);
   end Rate;
end Ricemath_Finite_Math.Periods_Rate;
