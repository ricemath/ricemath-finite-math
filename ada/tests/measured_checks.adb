with Ada.Command_Line;
with Ada.Numerics.Long_Elementary_Functions; use Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with Ricemath_Finite_Math; use Ricemath_Finite_Math;
with Ricemath_Finite_Math.Annuity;
with Ricemath_Finite_Math.Depreciation;
with Ricemath_Finite_Math.Measured;

--  Checks of the measured propagation in Ada, for Long_Float.
procedure Measured_Checks is
   package M is new Ricemath_Finite_Math.Measured (Long_Float);
   use M;
   package An is new Ricemath_Finite_Math.Annuity (Long_Float);
   package Dp is new Ricemath_Finite_Math.Depreciation (Long_Float);
   use type An.Meas.Note_Kind;
   use type Dp.Meas.Note_Kind;
   Failures : Natural := 0;

   procedure Check (Name : String; Ok : Boolean) is
   begin
      if not Ok then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAIL: " & Name);
      end if;
   end Check;

   --  Part 1 overloads: value bits equal the plain value, the gradient
   --  agrees with a central difference, the variance uses the correlation,
   --  and the near_limit and unavailable notes are kept.
   procedure Part1_Checks is
      Fd_Tol : constant Long_Float := 1.0e-5;
      --  Relative gap between a slope and a central difference of F.
      function Close (A, B : Long_Float) return Boolean
      is (abs (A - B) <= Fd_Tol * (1.0 + abs B));
      Rt   : constant An.Measured := (0.05, 0.004);
      Gr   : constant An.Measured := (0.02, 0.003);
      Pay  : constant An.Measured := (100.0, 2.0);
      Nn   : constant An.Measured := (10.0, 0.5);
      Fv   : constant An.Measured := (1000.0, 10.0);
      Cost : constant Dp.Measured := (1000.0, 10.0);
      Salv : constant Dp.Measured := (100.0, 5.0);
      H    : constant Long_Float := 1.0e-6;
      Corr2 : constant Dp.Correlation (1 .. 2, 1 .. 2) :=
        [[1.0, 0.6], [0.6, 1.0]];
      Corr3 : constant An.Correlation (1 .. 3, 1 .. 3) :=
        [[1.0, 0.5, 0.0], [0.5, 1.0, 0.0], [0.0, 0.0, 1.0]];
      P    : constant An.Measured_Result := An.Perpetuity (Rt, Pay, Begin_Of_Period);
      Gp   : constant An.Measured_Result := An.Growing_Perpetuity (Rt, Gr, Pay);
      Sf   : constant An.Measured_Result :=
        An.Sinking_Fund_Payment (Rt, Nn, Fv, End_Of_Period);
      Sl   : constant Dp.Measured_Result := Dp.Straight_Line (Cost, Salv, 5);
      Db   : constant Dp.Measured_Result :=
        Dp.Declining_Balance (Cost, Salv, 5, 2);
      function Raises_Unavailable (R : Dp.Measured_Result) return Boolean is
         V : Long_Float;
      begin
         V := Dp.Meas.Value (R);
         return V < 0.0;
      exception
         when Dp.Meas.Unavailable_Value =>
            return True;
      end Raises_Unavailable;
      function Plain_Sf (R, N, F : Long_Float) return Long_Float
      is (An.Sinking_Fund_Payment (R, N, F, End_Of_Period).Value);
      Gc   : constant An.Measured_Result :=
        An.Growing_Perpetuity (Rt, Gr, Pay, Corr3);
      Var  : constant Long_Float :=
        Gp.Grad (1) ** 2 * 0.004 ** 2 + Gp.Grad (2) ** 2 * 0.003 ** 2
        + Gp.Grad (3) ** 2 * 2.0 ** 2;
      Cov  : constant Long_Float :=
        Var + 2.0 * Gp.Grad (1) * Gp.Grad (2) * 0.5 * 0.004 * 0.003;
      Seam : constant An.Measured_Result :=
        An.Growing_Perpetuity ((0.0305, 0.001), (0.03, 0.0), Pay);
      Edge : constant An.Measured_Result :=
        An.Perpetuity ((0.001, 0.001), Pay, End_Of_Period);
      Dc   : constant Dp.Measured_Result :=
        Dp.Straight_Line (Cost, (100.0, 5.0), 5, Corr2);
      Zero : constant Dp.Measured_Result :=
        Dp.Declining_Balance (Cost, (0.0, 1.0), 5, 2);
      Zero_Exact : constant Dp.Measured_Result :=
        Dp.Declining_Balance (Cost, (0.0, 0.0), 5, 1);
   begin
      Check
        ("perpetuity bits",
         An.Meas.Value (P) = An.Perpetuity (0.05, 100.0, Begin_Of_Period).Value);
      Check
        ("growing_perpetuity bits",
         An.Meas.Value (Gp) = An.Growing_Perpetuity (0.05, 0.02, 100.0).Value);
      Check
        ("sinking bits", An.Meas.Value (Sf) = Plain_Sf (0.05, 10.0, 1000.0));
      Check
        ("straight_line bits",
         Dp.Meas.Value (Sl) = Dp.Straight_Line (1000.0, 100.0, 5).Value);
      Check
        ("declining bits",
         Dp.Meas.Value (Db) = Dp.Declining_Balance (1000.0, 100.0, 5, 2).Value);
      Check
        ("perpetuity slope rate",
         Close
           (P.Grad (1),
            (An.Perpetuity (0.05 + H, 100.0, Begin_Of_Period).Value
             - An.Perpetuity (0.05 - H, 100.0, Begin_Of_Period).Value)
            / (2.0 * H)));
      Check
        ("growing slope growth",
         Close
           (Gp.Grad (2),
            (An.Growing_Perpetuity (0.05, 0.02 + H, 100.0).Value
             - An.Growing_Perpetuity (0.05, 0.02 - H, 100.0).Value)
            / (2.0 * H)));
      Check
        ("sinking slope rate",
         Close
           (Sf.Grad (1),
            (Plain_Sf (0.05 + H, 10.0, 1000.0)
             - Plain_Sf (0.05 - H, 10.0, 1000.0))
            / (2.0 * H)));
      Check
        ("sinking slope nper",
         Close
           (Sf.Grad (2),
            (Plain_Sf (0.05, 10.0 + H, 1000.0)
             - Plain_Sf (0.05, 10.0 - H, 1000.0))
            / (2.0 * H)));
      Check
        ("declining slope cost",
         Close
           (Db.Grad (1),
            (Dp.Declining_Balance (1000.0 + H, 100.0, 5, 2).Value
             - Dp.Declining_Balance (1000.0 - H, 100.0, 5, 2).Value)
            / (2.0 * H)));
      Check
        ("declining slope salvage",
         Close
           (Db.Grad (2),
            (Dp.Declining_Balance (1000.0, 100.0 + H, 5, 2).Value
             - Dp.Declining_Balance (1000.0, 100.0 - H, 5, 2).Value)
            / (2.0 * H)));
      Check ("straight slope", Close (Sl.Grad (1), 0.2) and Close (Sl.Grad (2), -0.2));
      Check ("independent sd", abs (An.Meas.Std_Dev (Gp) - Sqrt (Var)) < 1.0e-9);
      Check ("correlated sd", abs (An.Meas.Std_Dev (Gc) - Sqrt (Cov)) < 1.0e-9);
      Check
        ("correlated sd differs", abs (An.Meas.Std_Dev (Gc) - An.Meas.Std_Dev (Gp)) > 1.0e-6);
      Check
        ("straight correlated",
         abs (Dp.Meas.Std_Dev (Dc) - Sqrt (2.6)) < 1.0e-9);
      Check
        ("seam near_limit",
         Seam.Err.Kind = Ok and then Seam.Note.Kind = An.Meas.Near_Limit);
      Check
        ("edge near_limit",
         Edge.Err.Kind = Ok and then Edge.Note.Kind = An.Meas.Near_Limit);
      Check ("far has no note", P.Note.Kind = An.Meas.No_Note);
      Check ("unavailable note", Zero.Note.Kind = Dp.Meas.Unavailable);
      Check ("unavailable raises", Raises_Unavailable (Zero));
      Check
        ("exact zero salvage is available",
         Zero_Exact.Err.Kind = Ok and then Zero_Exact.Note.Kind /= Dp.Meas.Unavailable);
   end Part1_Checks;
   Far   : constant Long_Float := Long_Float'Last;
   X     : constant Measured_Array (1 .. 2) := [(3.0, 0.1), (4.0, 0.2)];
   Lo    : constant Real_Array (1 .. 2) := [-Far, -Far];
   Hi    : constant Real_Array (1 .. 2) := [Far, Far];
   --  f = x1 * x2: gradient (4, 3), variance 0.16 + 0.36.
   R     : constant Measured_Result :=
     Propagate ("a,b", X, Lo, Hi, 12.0, (Kind => Ok), [4.0, 3.0]);
   Exact : constant Measured_Array (1 .. 2) := [(3.0, 0.0), (4.0, 0.0)];
   E     : constant Measured_Result :=
     Propagate ("a,b", Exact, Lo, Hi, 12.0, (Kind => Ok), [4.0, 3.0]);
   Neg   : constant Measured_Array (1 .. 2) := [(3.0, -0.1), (4.0, 0.0)];
   N     : constant Measured_Result :=
     Propagate ("a,b", Neg, Lo, Hi, 12.0, (Kind => Ok), [4.0, 3.0]);
begin
   Part1_Checks;
   Check ("value", Value (R) = 12.0);
   Check ("std_dev", abs (Std_Dev (R) - 0.72111025509279785) < 1.0e-12);
   Check ("exact", Std_Dev (E) = 0.0);
   Check ("negative", N.Err.Kind /= Ok);
   if Failures = 0 then
      Ada.Text_IO.Put_Line ("measured_checks: OK");
   else
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Measured_Checks;
