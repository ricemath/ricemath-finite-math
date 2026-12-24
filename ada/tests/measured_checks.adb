with Ada.Command_Line;
with Ada.Text_IO;
with Ricemath_Finite_Math; use Ricemath_Finite_Math;
with Ricemath_Finite_Math.Measured;

--  Checks of the measured propagation in Ada, for Long_Float.
procedure Measured_Checks is
   package M is new Ricemath_Finite_Math.Measured (Long_Float);
   use M;
   Failures : Natural := 0;

   procedure Check (Name : String; Ok : Boolean) is
   begin
      if not Ok then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAIL: " & Name);
      end if;
   end Check;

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
