with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Finite_Math.Solver;

package body Ricemath_Finite_Math.Annuity is
   use Numbers;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Roots is new Ricemath_Finite_Math.Solver (Real);
   package Timing is new Ricemath_Finite_Math.Types (Real);
   use Roots;
   use Timing;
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
      C := 1.0 + Rate * Factor (W);
      X := (if Kind = Present then -Nper else Nper) * Log_One_Plus (Rate);
      if Kind = Sinking then
         return
           Checked
             (if X = 0.0
              then Payment / (C * Nper)
              elsif X > 0.0
              then Payment * Math.Exp (-X) * Rate / (C * (-Expm1 (-X)))
              else Payment * Rate / (C * Expm1 (X)));
      end if;
      return
        Checked
          (Payment
           * C
           * ((if Kind = Present then -Expm1 (X) else Expm1 (X)) / Rate));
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
           * (-Expm1 (Nper * Log_One_Plus ((Growth - Rate) / (1.0 + Rate))))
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
         else Checked (Payment * (1.0 + Rate * Factor (W)) / Rate));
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
   Inf : constant Real := Real'Last;
   function Zero_Corner (X : Measured) return String
   is (if X.Std_Dev > 0.0 and then abs X.Value <= 2.0 * X.Std_Dev
       then "rate"
       else "");
   function Annuity_Pv
     (Rate, Nper, Payment : Measured;
      W                   : When_Kind;
      Corr                : Correlation := Meas.No_Correlation)
      return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Annuity_Pv (Rate.Value, Nper.Value, Payment.Value, W);
      G     : Meas.Real_Array (1 .. 3) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         declare
            A  : constant Meas.Series :=
              Meas.Ordinary (Rate.Value, Nper.Value);
            Wf : constant Real := Timing.Factor (W);
            C  : constant Real := 1.0 + Rate.Value * Wf;
         begin
            G :=
              [Payment.Value * (Wf * A.Sum + C * A.D_Rate),
               Payment.Value * C * A.D_Nper,
               C * A.Sum];
         end;
      end if;
      return
        Meas.Propagate
          ("rate,nper,payment",
           [Rate, Nper, Payment],
           [-1.0, 0.0, -Inf],
           [Inf, Inf, Inf],
           Plain.Value,
           Plain.Err,
           G,
           Corr,
           [True, False, False],
           Zero_Corner (Rate));
   end Annuity_Pv;
   function Annuity_Fv
     (Rate, Nper, Payment : Measured;
      W                   : When_Kind;
      Corr                : Correlation := Meas.No_Correlation)
      return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Annuity_Fv (Rate.Value, Nper.Value, Payment.Value, W);
      G     : Meas.Real_Array (1 .. 3) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         declare
            B  : constant Meas.Series :=
              Meas.Accumulation (Rate.Value, Nper.Value);
            Wf : constant Real := Timing.Factor (W);
            C  : constant Real := 1.0 + Rate.Value * Wf;
         begin
            G :=
              [Payment.Value * (Wf * B.Sum + C * B.D_Rate),
               Payment.Value * C * B.D_Nper,
               C * B.Sum];
         end;
      end if;
      return
        Meas.Propagate
          ("rate,nper,payment",
           [Rate, Nper, Payment],
           [-1.0, 0.0, -Inf],
           [Inf, Inf, Inf],
           Plain.Value,
           Plain.Err,
           G,
           Corr,
           [True, False, False],
           Zero_Corner (Rate));
   end Annuity_Fv;
   function Growing_Annuity_Pv
     (Rate, Growth, Nper, Payment : Measured;
      Corr                        : Correlation := Meas.No_Correlation)
      return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Growing_Annuity_Pv
          (Rate.Value, Growth.Value, Nper.Value, Payment.Value);
      G     : Meas.Real_Array (1 .. 4) := [others => 0.0];
      Sdd   : Real := 0.0;
      Dd    : constant Real := Rate.Value - Growth.Value;
   begin
      if Plain.Err.Kind = Ok then
         declare
            Rt : constant Real := Rate.Value;
            Gr : constant Real := Growth.Value;
            N  : constant Real := Nper.Value;
            P  : constant Real := Payment.Value;
         begin
            if Dd = 0.0 then
               declare
                  K : constant Real := 1.0 + Rt;
               begin
                  G :=
                    [-P * N / (K * K) - P * N * (N - 1.0) / (2.0 * K * K),
                     P * N * (N - 1.0) / (2.0 * K * K),
                     P / K,
                     N / K];
               end;
            else
               declare
                  Q  : constant Real := (1.0 + Gr) / (1.0 + Rt);
                  Qn : constant Real := Math."**" (Q, N);
                  F  : constant Real := 1.0 - Qn;
                  FR : constant Real := N * Qn / (1.0 + Rt);
                  FG : constant Real := -N * Qn / (1.0 + Gr);
                  FN : constant Real := -Qn * Math.Log (Q);
               begin
                  G :=
                    [P * (FR * Dd - F) / (Dd * Dd),
                     P * (FG * Dd + F) / (Dd * Dd),
                     P * FN / Dd,
                     F / Dd];
               end;
            end if;
         end;
      end if;
      Sdd :=
        Meas.Lin_Sd
          ([1.0, -1.0],
           [Rate.Std_Dev, Growth.Std_Dev],
           (if Corr'Length (1) = 0
            then Meas.No_Correlation
            else
              [[1.0, Corr (Corr'First (1), Corr'First (2) + 1)],
               [Corr (Corr'First (1), Corr'First (2) + 1), 1.0]]));
      return
        Meas.Propagate
          ("rate,growth,nper,payment",
           [Rate, Growth, Nper, Payment],
           [-1.0, -1.0, 0.0, -Inf],
           [Inf, Inf, Inf, Inf],
           Plain.Value,
           Plain.Err,
           G,
           Corr,
           [True, True, False, False],
           (if Sdd > 0.0 and then abs Dd <= 2.0 * Sdd then "rate" else ""));
   end Growing_Annuity_Pv;
   function Perpetuity
     (Rate, Payment : Measured;
      W             : When_Kind;
      Corr          : Correlation := Meas.No_Correlation)
      return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Perpetuity (Rate.Value, Payment.Value, W);
      G     : Meas.Real_Array (1 .. 2) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         G :=
           [-Payment.Value / (Rate.Value * Rate.Value),
            (1.0 + Rate.Value * Timing.Factor (W)) / Rate.Value];
      end if;
      return
        Meas.Propagate
          ("rate,payment",
           [Rate, Payment],
           [0.0, -Inf],
           [Inf, Inf],
           Plain.Value,
           Plain.Err,
           G,
           Corr,
           [True, False]);
   end Perpetuity;
   function Growing_Perpetuity
     (Rate, Growth, Payment : Measured;
      Corr                  : Correlation := Meas.No_Correlation)
      return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Growing_Perpetuity (Rate.Value, Growth.Value, Payment.Value);
      G     : Meas.Real_Array (1 .. 3) := [others => 0.0];
      Dd    : constant Real := Rate.Value - Growth.Value;
      Sdd   : constant Real :=
        Meas.Lin_Sd
          ([1.0, -1.0],
           [Rate.Std_Dev, Growth.Std_Dev],
           (if Corr'Length (1) = 0
            then Meas.No_Correlation
            else
              [[1.0, Corr (Corr'First (1), Corr'First (2) + 1)],
               [Corr (Corr'First (1), Corr'First (2) + 1), 1.0]]));
   begin
      if Plain.Err.Kind = Ok then
         G :=
           [-Payment.Value / (Dd * Dd), Payment.Value / (Dd * Dd), 1.0 / Dd];
      end if;
      return
        Meas.Propagate
          ("rate,growth,payment",
           [Rate, Growth, Payment],
           [-1.0, -1.0, -Inf],
           [Inf, Inf, Inf],
           Plain.Value,
           Plain.Err,
           G,
           Corr,
           [True, True, False],
           (if Sdd > 0.0 and then Dd - 2.0 * Sdd <= 0.0 then "rate" else ""));
   end Growing_Perpetuity;
   function Sinking_Fund_Payment
     (Rate, Nper, Future_Value : Measured;
      W                        : When_Kind;
      Corr                     : Correlation := Meas.No_Correlation)
      return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Sinking_Fund_Payment
          (Rate.Value, Nper.Value, Future_Value.Value, W);
      G     : Meas.Real_Array (1 .. 3) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         declare
            B  : constant Meas.Series :=
              Meas.Accumulation (Rate.Value, Nper.Value);
            Wf : constant Real := Timing.Factor (W);
            C  : constant Real := 1.0 + Rate.Value * Wf;
            S2 : constant Real := (C * B.Sum) * (C * B.Sum);
         begin
            G :=
              [-Future_Value.Value * (Wf * B.Sum + C * B.D_Rate) / S2,
               -Future_Value.Value * C * B.D_Nper / S2,
               1.0 / (C * B.Sum)];
         end;
      end if;
      return
        Meas.Propagate
          ("rate,nper,future_value",
           [Rate, Nper, Future_Value],
           [-1.0, 0.0, -Inf],
           [Inf, Inf, Inf],
           Plain.Value,
           Plain.Err,
           G,
           Corr,
           [True, True, False],
           Zero_Corner (Rate));
   end Sinking_Fund_Payment;
end Ricemath_Finite_Math.Annuity;
