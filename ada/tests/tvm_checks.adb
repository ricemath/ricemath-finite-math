with Ada.Strings.Fixed;
with Ada.Strings.Maps;
with Ada.Text_IO;
with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Finite_Math.Periods_Rate;
with Ricemath_Finite_Math.Tvm;
procedure Tvm_Checks (Path : String) is
   use Ricemath_Finite_Math;
   use AUnit.Assertions;
   package T is new Ricemath_Finite_Math.Tvm (Real);
   package P is new Ricemath_Finite_Math.Periods_Rate (Real);
   Rows, Error_Rows : Natural := 0;
   type Vec is array (Positive range <>) of Real;
   function Num (S : String) return Long_Float is
      Found : Boolean;
   begin
      return Fixture_Reader.Parse_Float (S, Found);
   end Num;
   Nan : constant Real := Real (Num ("NaN"));
   Inf : constant Real := Real (Num ("inf"));
   function Arg (S : String; N : Positive) return Real
   is (Real (Num (Fixture_Reader.Field
        (Ada.Strings.Fixed.Translate
           (S, Ada.Strings.Maps.To_Mapping (",", [ASCII.HT])), N))));
   function Timing (S : String) return When_Kind
   is (if S = "begin" then Begin_Of_Period else End_Of_Period);
   --  Given a fixture row, when the function runs, then value or error holds.
   procedure Row (Line : String) is
      function F (N : Positive) return String
      is (Fixture_Reader.Field (Line, N));
      Name : constant String := F (1);
      A    : constant String := F (4);
      W    : constant When_Kind := Timing (F (3));
      V    : Real;
      E    : Error;
   begin
      if Name not in "fv" | "pv" | "pmt" | "nper" | "rate" then
         return;
      end if;
      Rows := Rows + 1;
      if Name = "fv" then
         declare R : constant T.Scalar_Result := T.Fv (Arg (A, 1), Arg (A, 2), Arg (A, 3), Arg (A, 4), W); begin V := R.Value; E := R.Err; end;
      elsif Name = "pv" then
         declare R : constant T.Scalar_Result := T.Pv (Arg (A, 1), Arg (A, 2), Arg (A, 3), Arg (A, 4), W); begin V := R.Value; E := R.Err; end;
      elsif Name = "pmt" then
         declare R : constant T.Scalar_Result := T.Pmt (Arg (A, 1), Arg (A, 2), Arg (A, 3), Arg (A, 4), W); begin V := R.Value; E := R.Err; end;
      elsif Name = "nper" then
         declare R : constant P.Scalar_Result := P.Nper (Arg (A, 1), Arg (A, 2), Arg (A, 3), Arg (A, 4), W); begin V := R.Value; E := R.Err; end;
      else
         declare R : constant P.Scalar_Result := P.Rate (Arg (A, 1), Arg (A, 2), Arg (A, 3), Arg (A, 4), W); begin V := R.Value; E := R.Err; end;
      end if;
      if F (5)'Length >= 4 and then F (5) (F (5)'First .. F (5)'First + 3) = "err:" then
         Error_Rows := Error_Rows + 1;
         declare
            Kind : constant String := (case E.Kind is
              when Invalid_Input => "InvalidInput:" & E.Name.Data,
              when No_Value => "NoValue",
              when No_Solution => "NoSolution",
              when others => "unexpected");
         begin
            Assert (F (5) = "err:" & Kind, Name & F (2) & " " & Message (E));
         end;
      else
         Assert (E.Kind = Ok, Name & F (2) & " " & Message (E));
         Assert (Fixture_Reader.Within (Long_Float (V), Num (F (5)),
           Num (F (7)), Long_Float (Real'Epsilon), Num (F (6))),
           Name & F (2) & " value");
      end if;
   end Row;
   --  Given the Rust unit test, when run in Ada, then it gives the same result.
   procedure Unit_Port is
      E : Error;
   begin
      Assert (T.Fv (0.0, 10.0, -8.0, 100.0, End_Of_Period).Value = -20.0, "fv zero rate");
      Assert (T.Pmt (0.0, 10.0, 100.0, -20.0, Begin_Of_Period).Value = -8.0, "pmt zero rate");
      Assert (T.Pv (0.0, 4.0, 1.0, 1.0, End_Of_Period).Value = -5.0, "pv zero rate");
      E := T.Fv (-1.0, 1.0, 1.0, 1.0, End_Of_Period).Err;
      Assert (E.Kind = Invalid_Input and then E.Name.Data = "rate", "fv rate");
      E := T.Pmt (0.01, 0.0, 1.0, 1.0, End_Of_Period).Err;
      Assert (E.Kind = Invalid_Input and then E.Name.Data = "nper", "pmt nper");
      Assert (T.Fv (1.0, 2000.0, -1.0, -1.0, End_Of_Period).Err.Kind = No_Value, "fv overflow");
      Assert (P.Nper (0.0, -100.0, 1200.0, 0.0, End_Of_Period).Value = 12.0, "nper doc");
      Assert (P.Rate (12.0, -100.0, 1200.0, 0.0, End_Of_Period).Value = 0.0, "rate doc");
   end Unit_Port;
   --  Given undefined period counts and bad inputs, then errors are returned.
   procedure Error_Port is
      Bad : constant Vec := [Nan, Inf, -Inf];
      Names : constant array (1 .. 3) of String (1 .. 3) := ["pmt", "pv ", "fv "];
      E1, E2 : Error;
   begin
      for W in When_Kind loop
         Assert (P.Nper (0.0, 0.0, 0.0, 0.0, W).Err.Kind = No_Value, "zero payment");
         Assert (P.Nper (1.0, -2.0 / (1.0 + (if W = Begin_Of_Period then 1.0 else 0.0)), 2.0, 1.0, W).Err.Kind = No_Value, "zero denominator");
      end loop;
      for B of Bad loop
         for I in 1 .. 3 loop
            declare
               Args : Vec := [-100.0, 1200.0, 0.0];
            begin
               Args (I) := B;
               E1 := P.Nper (0.0, Args (1), Args (2), Args (3), End_Of_Period).Err;
               E2 := P.Rate (12.0, Args (1), Args (2), Args (3), End_Of_Period).Err;
               Assert (E1.Kind = Invalid_Input and then E2.Kind = Invalid_Input and then E1.Name.Data = Ada.Strings.Fixed.Trim (Names (I), Ada.Strings.Both) and then E2.Name.Data = E1.Name.Data, "bad " & Names (I));
            end;
         end loop;
         E1 := P.Nper (B, -100.0, 1200.0, 0.0, End_Of_Period).Err;
         E2 := P.Rate (B, -100.0, 1200.0, 0.0, End_Of_Period).Err;
         Assert (E1.Name.Data = "rate" and then E2.Name.Data = "nper", "bad rate and nper");
      end loop;
   end Error_Port;
   --  Given a negative period count, when nper runs, then the TVM residual holds.
   procedure Negative_Nper is
      Rates : constant Vec := [0.0, 1.0e-9, 1.0e-4, -0.01];
      Pay : constant Real := -640.0;
      Fut : constant Real := Real (6_277.172_000_000_000_5);
      N : P.Scalar_Result;
   begin
      for R of Rates loop
         for W in When_Kind loop
            N := P.Nper (R, 20.0, Pay, Fut, W);
            Assert (N.Err.Kind = Ok and then N.Value < 0.0, "negative nper");
            declare
               use Ada.Numerics.Long_Elementary_Functions;
               Rl : constant Long_Float := Long_Float (R);
               X  : constant Long_Float := Long_Float (N.Value) * Log (1.0 + Rl);
               Em : constant Long_Float :=
                 (if abs X < 1.0e-4 then X + X * X / 2.0 + X ** 3 / 6.0 else Exp (X) - 1.0);
               Ann : constant Long_Float := (if Rl = 0.0 then Long_Float (N.Value) else Em / Rl);
               Pr  : constant Long_Float := Long_Float (Pay) * Exp (X);
               Py  : constant Long_Float :=
                 20.0 * (1.0 + (if W = Begin_Of_Period then Rl else 0.0)) * Ann;
               Sc  : constant Long_Float := abs Long_Float (Fut) + abs Pr + abs Py;
            begin
               Assert (abs (-(Pr + Py) - Long_Float (Fut)) <= 128.0 * Long_Float (Real'Epsilon) * Sc, "negative nper residual" & Long_Float'Image (Rl) & Long_Float'Image (Long_Float (N.Value)) & Long_Float'Image (-(Pr + Py) - Long_Float (Fut)) & Long_Float'Image (Sc));
            end;
         end loop;
      end loop;
   end Negative_Nper;
   --  Given a rate and a payment, when rate solves, then fv returns the target.
   procedure Recovery is
      Rt : P.Scalar_Result;
      Back : T.Scalar_Result;
   begin
      for W in When_Kind loop
         Rt := P.Rate (120.0, -100.0, -100.0, 15692.93, W);
         Assert (Rt.Err.Kind = Ok, "rate solved");
         Back := T.Fv (Rt.Value, 120.0, -100.0, -100.0, W);
         Assert (abs Long_Float (Back.Value - 15692.93) <= 1.0e4 * Long_Float (Real'Epsilon) * 15692.93, "fv at rate");
      end loop;
   end Recovery;
   File : Ada.Text_IO.File_Type;
begin
   Unit_Port;
   Error_Port;
   Negative_Nper;
   Recovery;
   Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
      begin
         if Line'Length > 0 and then Line (Line'First) /= '#'
           and then Fixture_Reader.Field (Line, 1) /= "function"
         then
            Row (Line);
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Assert (Rows > 100 and then Error_Rows > 0, "fixture rows present");
end Tvm_Checks;
