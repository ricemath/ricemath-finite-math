with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Finite_Math.Solver;

package body Ricemath_Finite_Math.Tvm is
   use Numbers;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Roots is new Ricemath_Finite_Math.Solver (Real);
   package Timing is new Ricemath_Finite_Math.Types (Real);

   function Fv
     (Rate, Nper, Payment, Present_Value : Real; W : When_Kind)
      return Scalar_Result
   is
      E    : constant Error :=
        Rate_Check ("rate", Rate)
        and Term_Check (Nper)
        and Finite_Check ("pmt", Payment)
        and Finite_Check ("pv", Present_Value);
      C, X : Real;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      if Rate = 0.0 then
         return Checked (-(Present_Value + Payment * Nper));
      end if;
      C := 1.0 + Rate * Timing.Factor (W);
      X := Nper * Log_One_Plus (Rate);
      return
        Checked
          (-(Present_Value
             * Math.Exp (X)
             + Payment * C * (Roots.Expm1 (X) / Rate)));
   end Fv;

   function Pv
     (Rate, Nper, Payment, Future_Value : Real; W : When_Kind)
      return Scalar_Result
   is
      E    : constant Error :=
        Rate_Check ("rate", Rate)
        and Term_Check (Nper)
        and Finite_Check ("pmt", Payment)
        and Finite_Check ("fv", Future_Value);
      C, X : Real;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      if Rate = 0.0 then
         return Checked (-(Future_Value + Payment * Nper));
      end if;
      C := 1.0 + Rate * Timing.Factor (W);
      X := Nper * Log_One_Plus (Rate);
      if X > 0.0 then
         return
           Checked
             (-(Future_Value * Math.Exp (-X))
              + Payment * C * (Roots.Expm1 (-X) / Rate));
      end if;
      return
        Checked
          (-(Future_Value + Payment * C * (Roots.Expm1 (X) / Rate))
           / Math.Exp (X));
   end Pv;

   function Pmt
     (Rate, Nper, Present_Value, Future_Value : Real; W : When_Kind)
      return Scalar_Result
   is
      E    : constant Error :=
        Rate_Check ("rate", Rate)
        and Term_Check (Nper, True)
        and Finite_Check ("pv", Present_Value)
        and Finite_Check ("fv", Future_Value);
      C, X : Real;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      if Rate = 0.0 then
         return Checked (-(Future_Value + Present_Value) / Nper);
      end if;
      C := 1.0 + Rate * Timing.Factor (W);
      X := Nper * Log_One_Plus (Rate);
      if X = 0.0 then
         --  The exponent underflowed: Rate/expm1(X) tends to 1/Nper.
         return Checked (-(Future_Value + Present_Value) / (C * Nper));
      elsif X > 0.0 then
         return
           Checked
             (-(Future_Value * Math.Exp (-X) + Present_Value)
              * Rate
              / (C * (-Roots.Expm1 (-X))));
      end if;
      return
        Checked
          (-(Future_Value + Present_Value * Math.Exp (X))
           * Rate
           / (C * Roots.Expm1 (X)));
   end Pmt;
end Ricemath_Finite_Math.Tvm;
