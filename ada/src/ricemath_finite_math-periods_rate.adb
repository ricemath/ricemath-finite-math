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
      E                     : constant Error :=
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
           (0.0, No_Value_Error ("the period formula has a zero denominator"));
      end if;
      Argument := -Rate * (Future_Value + Present_Value) / Denominator;
      if Argument <= -1.0 then
         return
           (0.0, No_Value_Error ("the period formula has no real logarithm"));
      end if;
      return Checked (Log_One_Plus (Argument) / Log_One_Plus (Rate));
   end Nper;

   function Rate
     (Nper, Payment, Present_Value, Future_Value : Real; W : When_Kind)
      return Scalar_Result
   is
      E    : constant Error :=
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
   Inf : constant Real := Real'Last;
   function Nper
     (Rate, Payment, Present_Value, Future_Value : Measured;
      W                                          : When_Kind;
      Corr                                       : Correlation :=
        Meas.No_Correlation) return Measured_Result
   is
      Plain  : constant Scalar_Result :=
        Nper
          (Rate.Value,
           Payment.Value,
           Present_Value.Value,
           Future_Value.Value,
           W);
      G      : Meas.Real_Array (1 .. 4) := [others => 0.0];
      U      : constant Meas.Real_Array (1 .. 4) :=
        [Rate.Std_Dev,
         Payment.Std_Dev,
         Present_Value.Std_Dev,
         Future_Value.Std_Dev];
      Poison : Boolean := False;
      Corner : Boolean := False;
   begin
      if Plain.Err.Kind = Ok then
         declare
            R    : constant Real := Rate.Value;
            Pm   : constant Real := Payment.Value;
            Pv   : constant Real := Present_Value.Value;
            S    : constant Real := Future_Value.Value + Pv;
            C    : constant Real := 1.0 + R * Timing.Factor (W);
            D    : constant Real := Pm * C + Pv * R;
            K    : constant Real := Pm * Timing.Factor (W) + Pv;
            Sd_D : constant Real := Meas.Lin_Sd ([K, C, R, 0.0], U, Corr);
         begin
            Corner := Rate.Std_Dev > 0.0 and then abs R <= 2.0 * Rate.Std_Dev;
            --  Seam: the denominator is 0 (a pole of the period formula).
            if Sd_D > 0.0 and then abs D <= 2.0 * Sd_D then
               Poison := True;
            else
               declare
                  A    : constant Real := -R * S / D;
                  DA   : constant Meas.Real_Array (1 .. 4) :=
                    [-S / D + R * S * K / (D * D),
                     R * S * C / (D * D),
                     -R / D + R * R * S / (D * D),
                     -R / D];
                  Sd_A : constant Real := Meas.Lin_Sd (DA, U, Corr);
               begin
                  --  Seam: the logarithm argument reaches -1.
                  if Sd_A > 0.0 and then 1.0 + A <= 2.0 * Sd_A then
                     Poison := True;
                  elsif R = 0.0 then
                     G :=
                       [S
                        * K
                        / (Pm * Pm)
                        - S * S / (2.0 * Pm * Pm)
                        - S / (2.0 * Pm),
                        S / (Pm * Pm),
                        -1.0 / Pm,
                        -1.0 / Pm];
                  else
                     declare
                        L   : constant Real := Log_One_Plus (R);
                        Big : constant Real := Log_One_Plus (A);
                        Opa : constant Real := 1.0 + A;
                     begin
                        G :=
                          [DA (1) / (Opa * L) - Big / (L * L * (1.0 + R)),
                           DA (2) / (Opa * L),
                           DA (3) / (Opa * L),
                           DA (4) / (Opa * L)];
                     end;
                  end if;
               end;
            end if;
         end;
         if Poison then
            G := [others => Inf];
         end if;
      end if;
      return
        Meas.Propagate
          ("rate,pmt,pv,fv",
           [Rate, Payment, Present_Value, Future_Value],
           [-1.0, -Inf, -Inf, -Inf],
           [Inf, Inf, Inf, Inf],
           Plain.Value,
           Plain.Err,
           G,
           Corr,
           [True, False, False, False],
           (if Corner then "rate" else ""));
   end Nper;
   function Rate
     (Nper, Payment, Present_Value, Future_Value : Measured;
      W                                          : When_Kind;
      Corr                                       : Correlation :=
        Meas.No_Correlation) return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Rate
          (Nper.Value,
           Payment.Value,
           Present_Value.Value,
           Future_Value.Value,
           W);
      G     : Meas.Real_Array (1 .. 4) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         declare
            R     : constant Real := Plain.Value;
            N     : constant Real := Nper.Value;
            Pm    : constant Real := Payment.Value;
            Pv    : constant Real := Present_Value.Value;
            L     : constant Real := Log_One_Plus (R);
            Gr    : constant Real := Math.Exp (N * L);
            B     : constant Meas.Series := Meas.Accumulation (R, N);
            Wf    : constant Real := Timing.Factor (W);
            C     : constant Real := 1.0 + R * Wf;
            F_R   : constant Real :=
              Pv * N * Gr / (1.0 + R) + Pm * (Wf * B.Sum + C * B.D_Rate);
            F_N   : constant Real := Pv * Gr * L + Pm * C * B.D_Nper;
            Scale : constant Real :=
              abs (Pv * N * Gr) + abs (Pm * C * B.Sum) + abs (Pm * Wf * B.Sum);
         begin
            if not Finite (F_R) or else abs F_R <= 1.0e-12 * Scale then
               G := [others => Inf];
            else
               G := [-F_N / F_R, -(C * B.Sum) / F_R, -Gr / F_R, -1.0 / F_R];
            end if;
         end;
      end if;
      return
        Meas.Propagate
          ("nper,pmt,pv,fv",
           [Nper, Payment, Present_Value, Future_Value],
           [0.0, -Inf, -Inf, -Inf],
           [Inf, Inf, Inf, Inf],
           Plain.Value,
           Plain.Err,
           G,
           Corr,
           [True, False, False, False]);
   end Rate;
end Ricemath_Finite_Math.Periods_Rate;
