with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Finite_Math.Solver;

package body Ricemath_Finite_Math.Depreciation is
   use Numbers;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Stable is new Ricemath_Finite_Math.Solver (Real);
   function Asset (Cost, Salvage : Real; Life : Count) return Error is
      E : constant Error :=
        Bound_Check ("cost", Cost, True) and Bound_Check ("salvage", Salvage);
   begin
      return
        (if E.Kind /= Ok
         then E
         elsif Salvage > Cost
         then Invalid_Input_Error ("salvage", "must not exceed cost")
         else Count_Check ("life", Life));
   end Asset;
   function Straight_Line
     (Cost, Salvage : Real; Life : Count) return Scalar_Result
   is
      E : constant Error := Asset (Cost, Salvage, Life);
   begin
      return
        (if E.Kind /= Ok
         then (0.0, E)
         else Checked ((Cost - Salvage) / Real (Life)));
   end Straight_Line;
   function Declining_Balance
     (Cost, Salvage : Real; Life, Period : Count) return Scalar_Result
   is
      E        : constant Error :=
        Asset (Cost, Salvage, Life) and Count_Check ("period", Period, Life);
      Ratio, X : Real;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      if Salvage = 0.0 then
         return Checked (if Period = 1 then Cost else 0.0);
      end if;
      Ratio := Salvage / Cost;
      X :=
        (if Salvage > Cost / 2.0
         then Log_One_Plus ((Salvage - Cost) / Cost)
         elsif Ratio = 0.0
         then Log (Salvage) - Log (Cost)
         else Log (Ratio));
      X := X / Real (Life);
      return
        Checked
          (Cost * Math.Exp (Real (Period - 1) * X) * (-Stable.Expm1 (X)));
   end Declining_Balance;
   function Double_Declining_Balance
     (Cost, Salvage : Real; Life, Period : Count) return Scalar_Result
   is
      E                          : constant Error :=
        Asset (Cost, Salvage, Life) and Count_Check ("period", Period, Life);
      Rate, Book, Dep, Remaining : Real;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      Rate := 2.0 / Real (Life);
      Book := Cost;
      Dep := 0.0;
      for P in 1 .. Period loop
         Remaining := Book - Salvage;
         if Remaining <= 0.0 then
            return Checked (0.0);
         end if;
         Dep :=
           (if Rate >= 1.0
            then Remaining
            else Real'Min (Book * Rate, Remaining));
         Book := Book - Dep;
      end loop;
      return Checked (Dep);
   end Double_Declining_Balance;
   function Sum_Of_Years_Digits
     (Cost, Salvage : Real; Life, Period : Count) return Scalar_Result
   is
      E         : constant Error :=
        Asset (Cost, Salvage, Life) and Count_Check ("period", Period, Life);
      N, Weight : Real;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      N := Real (Life);
      Weight := (Real (Life - Period + 1) / N) * (2.0 / (N + 1.0));
      return Checked ((Cost - Salvage) * Weight);
   end Sum_Of_Years_Digits;
end Ricemath_Finite_Math.Depreciation;
