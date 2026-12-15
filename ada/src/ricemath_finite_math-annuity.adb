with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Finite_Math.Solver;

package body Ricemath_Finite_Math.Annuity is
   use Numbers;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Roots is new Ricemath_Finite_Math.Solver (Real);
   function Factor (W : When_Kind) return Real
   is (if W = Begin_Of_Period then 1.0 else 0.0);
   function Inputs
     (Rate, Nper, Payment : Real;
      Positive_Only       : Boolean := False;
      Name                : String := "payment") return Error
   is
      E : Error := Rate_Check ("rate", Rate);
   begin
      if E.Kind = Ok then
         E := Term_Check (Nper, Positive_Only);
      end if;
      if E.Kind = Ok then
         E := Finite_Check (Name, Payment);
      end if;
      return E;
   end Inputs;
   function Level
     (Rate, Nper, Payment : Real; W : When_Kind; Future : Boolean)
      return Scalar_Result
   is
      E    : constant Error := Inputs (Rate, Nper, Payment);
      C, X : Real;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      if Rate = 0.0 then
         return Checked (Payment * Nper);
      end if;
      C := 1.0 + Rate * Factor (W);
      X := (if Future then Nper else -Nper) * Log_One_Plus (Rate);
      return
        Checked
          (Payment
           * C
           * ((if Future then Roots.Expm1 (X) else -Roots.Expm1 (X)) / Rate));
   end Level;
   function Annuity_Pv
     (Rate, Nper, Payment : Real; W : When_Kind) return Scalar_Result
   is (Level (Rate, Nper, Payment, W, False));
   function Annuity_Fv
     (Rate, Nper, Payment : Real; W : When_Kind) return Scalar_Result
   is (Level (Rate, Nper, Payment, W, True));
   function Growing_Annuity_Pv
     (Rate, Growth, Nper, Payment : Real) return Scalar_Result
   is
      E : Error := Rate_Check ("rate", Rate);
   begin
      if E.Kind = Ok then
         E := Rate_Check ("growth", Growth);
      end if;
      if E.Kind = Ok then
         E := Term_Check (Nper);
      end if;
      if E.Kind = Ok then
         E := Finite_Check ("payment", Payment);
      end if;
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
      E : Error := Rate_Check ("rate", Rate);
   begin
      if E.Kind = Ok then
         E := Finite_Check ("payment", Payment);
      end if;
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      if Rate <= 0.0 then
         return (0.0, No_Value_Error ("perpetuity requires a positive rate"));
      end if;
      return Checked (Payment * (1.0 + Rate * Factor (W)) / Rate);
   end Perpetuity;
   function Growing_Perpetuity
     (Rate, Growth, Payment : Real) return Scalar_Result
   is
      E : Error := Rate_Check ("rate", Rate);
   begin
      if E.Kind = Ok then
         E := Rate_Check ("growth", Growth);
      end if;
      if E.Kind = Ok then
         E := Finite_Check ("payment", Payment);
      end if;
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      if Rate <= Growth then
         return
           (0.0,
            No_Value_Error
              ("rate must exceed growth for a growing perpetuity"));
      end if;
      return Checked (Payment / (Rate - Growth));
   end Growing_Perpetuity;
   function Sinking_Fund_Payment
     (Rate, Nper, Future_Value : Real; W : When_Kind) return Scalar_Result
   is
      E    : constant Error :=
        Inputs (Rate, Nper, Future_Value, True, "future_value");
      C, X : Real;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      if Rate = 0.0 then
         return Checked (Future_Value / Nper);
      end if;
      C := 1.0 + Rate * Factor (W);
      X := Nper * Log_One_Plus (Rate);
      return
        Checked
          (if X = 0.0
           then Future_Value / (C * Nper)
           elsif X > 0.0
           then Future_Value * Math.Exp (-X) * Rate / (C * (-Roots.Expm1 (-X)))
           else Future_Value * Rate / (C * Roots.Expm1 (X)));
   end Sinking_Fund_Payment;
end Ricemath_Finite_Math.Annuity;
