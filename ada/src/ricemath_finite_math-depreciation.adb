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
   Inf : constant Real := Real'Last;
   --  A real beyond Real'Last (an infinite slope); Big is never static.
   function Neg_Inf (Big : Real) return Real
   is (-Big * 2.0);
   function Corner_Of
     (Cost, Salvage : Measured; Corr : Correlation) return String
   is
      Gap : constant Real :=
        Meas.Lin_Sd ([1.0, -1.0], [Cost.Std_Dev, Salvage.Std_Dev], Corr);
   begin
      return
        (if Gap > 0.0 and then Cost.Value - Salvage.Value <= 2.0 * Gap
         then "salvage"
         else "");
   end Corner_Of;
   function Dep_Propagate
     (Cost, Salvage : Measured;
      Plain         : Scalar_Result;
      G             : Meas.Real_Array;
      Corr          : Correlation) return Measured_Result
   is (Meas.Propagate
         ("cost,salvage",
          [Cost, Salvage],
          [0.0, 0.0],
          [Inf, Inf],
          Plain.Value,
          Plain.Err,
          G,
          Corr,
          [True, False],
          Corner_Of (Cost, Salvage, Corr)));
   function Straight_Line
     (Cost, Salvage : Measured;
      Life          : Count;
      Corr          : Correlation := Meas.No_Correlation)
      return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Straight_Line (Cost.Value, Salvage.Value, Life);
      G     : Meas.Real_Array (1 .. 2) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         G := [1.0 / Real (Life), -1.0 / Real (Life)];
      end if;
      return Dep_Propagate (Cost, Salvage, Plain, G, Corr);
   end Straight_Line;
   function Declining_Balance
     (Cost, Salvage : Measured;
      Life, Period  : Count;
      Corr          : Correlation := Meas.No_Correlation)
      return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Declining_Balance (Cost.Value, Salvage.Value, Life, Period);
      G     : Meas.Real_Array (1 .. 2) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         declare
            C  : constant Real := Cost.Value;
            S  : constant Real := Salvage.Value;
            L  : constant Real := Real (Life);
            Pm : constant Real := Real (Period - 1);
         begin
            if S <= 0.0 then
               G :=
                 [(if Period = 1 then 1.0 else 0.0),
                  (if Life = 1 then -1.0 else Neg_Inf (Real'Last))];
            else
               declare
                  Q  : constant Real := Math.Exp (Math.Log (S / C) / L);
                  Qp : constant Real := Math."**" (Q, Pm);
               begin
                  G :=
                    [Qp * (1.0 - Q) - (Pm * Qp * (1.0 - Q) - Qp * Q) / L,
                     C * Qp / (L * S) * (Pm - (Pm + 1.0) * Q)];
               end;
            end if;
         end;
      end if;
      return Dep_Propagate (Cost, Salvage, Plain, G, Corr);
   end Declining_Balance;
end Ricemath_Finite_Math.Depreciation;
