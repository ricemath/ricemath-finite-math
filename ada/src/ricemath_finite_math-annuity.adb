with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Finite_Math.Solver;

package body Ricemath_Finite_Math.Annuity is
   use Numbers;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Roots is new Ricemath_Finite_Math.Solver (Real);
   package Timing is new Ricemath_Finite_Math.Types (Real);
   type Level_Kind is (Present, Future, Sinking);
   function Level
     (Rate, Nper, Payment : Real; W : When_Kind; Kind : Level_Kind)
      return Scalar_Result
   is
      E    : constant Error :=
        Rate_Check ("rate", Rate)
        and Term_Check (Nper, Kind = Sinking)
        and Finite_Check
              ((if Kind = Sinking then "future_value" else "payment"),
               Payment);
      C, X : Real;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      if Rate = 0.0 then
         return
           Checked
             ((if Kind = Sinking then Payment / Nper else Payment * Nper));
      end if;
      C := 1.0 + Rate * Timing.Factor (W);
      X := (if Kind = Present then -Nper else Nper) * Log_One_Plus (Rate);
      if Kind = Sinking then
         return
           Checked
             (if X = 0.0
              then Payment / (C * Nper)
              elsif X > 0.0
              then Payment * Math.Exp (-X) * Rate / (C * (-Roots.Expm1 (-X)))
              else Payment * Rate / (C * Roots.Expm1 (X)));
      end if;
      return
        Checked
          (Payment
           * C
           * ((if Kind = Present then -Roots.Expm1 (X) else Roots.Expm1 (X))
              / Rate));
   end Level;
   function Annuity_Pv
     (Rate, Nper, Payment : Real; W : When_Kind) return Scalar_Result
   is (Level (Rate, Nper, Payment, W, Present));
   function Annuity_Fv
     (Rate, Nper, Payment : Real; W : When_Kind) return Scalar_Result
   is (Level (Rate, Nper, Payment, W, Future));
   function Sinking_Fund_Payment
     (Rate, Nper, Future_Value : Real; W : When_Kind) return Scalar_Result
   is (Level (Rate, Nper, Future_Value, W, Sinking));
   function Growing_Annuity_Pv
     (Rate, Growth, Nper, Payment : Real) return Scalar_Result
   is
      E : constant Error :=
        Rate_Check ("rate", Rate)
        and Rate_Check ("growth", Growth)
        and Term_Check (Nper)
        and Finite_Check ("payment", Payment);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      if Rate = Growth then
         return Checked (Payment * Nper / (1.0 + Rate));
      end if;
      return
        Checked
          (Payment
           * (-Roots.Expm1
                 (Nper * Log_One_Plus ((Growth - Rate) / (1.0 + Rate))))
           / (Rate - Growth));
   end Growing_Annuity_Pv;
   function Perpetuity
     (Rate, Payment : Real; W : When_Kind) return Scalar_Result
   is
      E : constant Error :=
        Rate_Check ("rate", Rate) and Finite_Check ("payment", Payment);
   begin
      return
        (if E.Kind /= Ok
         then (0.0, E)
         elsif Rate <= 0.0
         then (0.0, No_Value_Error ("perpetuity requires a positive rate"))
         else Checked (Payment * (1.0 + Rate * Timing.Factor (W)) / Rate));
   end Perpetuity;
   function Growing_Perpetuity
     (Rate, Growth, Payment : Real) return Scalar_Result
   is
      E : constant Error :=
        Rate_Check ("rate", Rate)
        and Rate_Check ("growth", Growth)
        and Finite_Check ("payment", Payment);
   begin
      return
        (if E.Kind /= Ok
         then (0.0, E)
         elsif Rate <= Growth
         then
           (0.0,
            No_Value_Error
              ("rate must exceed growth for a growing perpetuity"))
         else Checked (Payment / (Rate - Growth)));
   end Growing_Perpetuity;
end Ricemath_Finite_Math.Annuity;
