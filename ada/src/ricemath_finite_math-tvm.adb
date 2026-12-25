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
   Inf : constant Real := Real'Last;
   function Zero_Corner (X : Measured) return String
   is (if X.Std_Dev > 0.0 and then abs X.Value <= 2.0 * X.Std_Dev
       then "rate"
       else "");
   function Fv
     (Rate, Nper, Payment, Present_Value : Measured;
      W                                  : When_Kind;
      Corr                               : Correlation := Meas.No_Correlation)
      return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Fv (Rate.Value, Nper.Value, Payment.Value, Present_Value.Value, W);
      G     : Meas.Real_Array (1 .. 4) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         declare
            R  : constant Real := Rate.Value;
            N  : constant Real := Nper.Value;
            L  : constant Real := Log_One_Plus (R);
            Gr : constant Real := Math.Exp (N * L);
            B  : constant Meas.Series := Meas.Accumulation (R, N);
            Wf : constant Real := Timing.Factor (W);
            C  : constant Real := 1.0 + R * Wf;
         begin
            G :=
              [-(Present_Value.Value
                 * N
                 * Gr
                 / (1.0 + R)
                 + Payment.Value * (Wf * B.Sum + C * B.D_Rate)),
               -(Present_Value.Value * Gr * L + Payment.Value * C * B.D_Nper),
               -C * B.Sum,
               -Gr];
         end;
      end if;
      return
        Meas.Propagate
          ("rate,nper,pmt,pv",
           [Rate, Nper, Payment, Present_Value],
           [-1.0, 0.0, -Inf, -Inf],
           [Inf, Inf, Inf, Inf],
           Plain.Value,
           Plain.Err,
           G,
           Corr,
           [True, False, False, False],
           Zero_Corner (Rate));
   end Fv;
   function Pv
     (Rate, Nper, Payment, Future_Value : Measured;
      W                                 : When_Kind;
      Corr                              : Correlation := Meas.No_Correlation)
      return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Pv (Rate.Value, Nper.Value, Payment.Value, Future_Value.Value, W);
      G     : Meas.Real_Array (1 .. 4) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         declare
            R  : constant Real := Rate.Value;
            N  : constant Real := Nper.Value;
            L  : constant Real := Log_One_Plus (R);
            E  : constant Real := Math.Exp (-N * L);
            A  : constant Meas.Series := Meas.Ordinary (R, N);
            Wf : constant Real := Timing.Factor (W);
            C  : constant Real := 1.0 + R * Wf;
         begin
            G :=
              [Future_Value.Value
               * N
               * E
               / (1.0 + R)
               - Payment.Value * (Wf * A.Sum + C * A.D_Rate),
               Future_Value.Value * L * E - Payment.Value * C * A.D_Nper,
               -C * A.Sum,
               -E];
         end;
      end if;
      return
        Meas.Propagate
          ("rate,nper,pmt,fv",
           [Rate, Nper, Payment, Future_Value],
           [-1.0, 0.0, -Inf, -Inf],
           [Inf, Inf, Inf, Inf],
           Plain.Value,
           Plain.Err,
           G,
           Corr,
           [True, False, False, False],
           Zero_Corner (Rate));
   end Pv;
   function Pmt
     (Rate, Nper, Present_Value, Future_Value : Measured;
      W                                       : When_Kind;
      Corr                                    : Correlation :=
        Meas.No_Correlation) return Measured_Result
   is
      Plain : constant Scalar_Result :=
        Pmt
          (Rate.Value, Nper.Value, Present_Value.Value, Future_Value.Value, W);
      G     : Meas.Real_Array (1 .. 4) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         declare
            R      : constant Real := Rate.Value;
            N      : constant Real := Nper.Value;
            L      : constant Real := Log_One_Plus (R);
            Gr     : constant Real := Math.Exp (N * L);
            B      : constant Meas.Series := Meas.Accumulation (R, N);
            Wf     : constant Real := Timing.Factor (W);
            C      : constant Real := 1.0 + R * Wf;
            Top    : constant Real :=
              Future_Value.Value + Present_Value.Value * Gr;
            Bottom : constant Real := C * B.Sum;
            DTop   : constant Meas.Real_Array (1 .. 4) :=
              [Present_Value.Value * N * Gr / (1.0 + R),
               Present_Value.Value * Gr * L,
               Gr,
               1.0];
            DBot   : constant Meas.Real_Array (1 .. 4) :=
              [Wf * B.Sum + C * B.D_Rate, C * B.D_Nper, 0.0, 0.0];
         begin
            for I in 1 .. 4 loop
               G (I) :=
                 -(DTop (I) * Bottom - Top * DBot (I)) / (Bottom * Bottom);
            end loop;
         end;
      end if;
      return
        Meas.Propagate
          ("rate,nper,pv,fv",
           [Rate, Nper, Present_Value, Future_Value],
           [-1.0, 0.0, -Inf, -Inf],
           [Inf, Inf, Inf, Inf],
           Plain.Value,
           Plain.Err,
           G,
           Corr,
           [True, False, False, False],
           Zero_Corner (Rate));
   end Pmt;
end Ricemath_Finite_Math.Tvm;
