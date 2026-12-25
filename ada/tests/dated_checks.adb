with Ada.Command_Line;
with Ada.Strings.Fixed;
with Ada.Strings;
with Ada.Text_IO;
with Fixture_Reader;
with Ricemath_Finite_Math; use Ricemath_Finite_Math;
with Ricemath_Finite_Math.Dated;

--  Replays tests/fixtures/dated.tsv (read in place) in Ada, for Long_Float,
--  with the tolerance of tests/dated.rs, and tests invalid input.
procedure Dated_Checks is
   package D is new Ricemath_Finite_Math.Dated (Long_Float);
   use D;
   Eps      : constant Long_Float := Long_Float'Model_Epsilon;
   Path     : constant String := "../../tests/fixtures/dated.tsv";
   Failures : Natural := 0;
   Seen     : array (1 .. 4) of Natural := [others => 0];
   --  xnpv, xirr, roots, err rows replayed

   procedure Check (Name : String; Ok : Boolean) is
   begin
      if not Ok then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAIL: " & Name);
      end if;
   end Check;

   function Num (Line : String; I : Positive) return Long_Float is
      Found : Boolean;
   begin
      return Fixture_Reader.Parse_Float (Fixture_Reader.Field (Line, I), Found);
   end Num;

   function Is_Kind (Line, Kind : String) return Boolean
   is (Fixture_Reader.Field (Line, 1) = Kind);

   procedure Xnpv_Row (Line : String) is
      K : constant Positive := Positive (Num (Line, 3));
      P : Vector (1 .. K);
      Dy : Day_Vector (1 .. K);
      Y : Vector (1 .. K);
      O0 : constant Long_Float := Num (Line, 4 + 2 * K);
      O1 : constant Long_Float := Num (Line, 5 + 2 * K);
      Rate : constant Long_Float := Num (Line, 2);
   begin
      for I in 1 .. K loop
         P (I) := Num (Line, 3 + I);
         Dy (I) := Long_Long_Integer (Num (Line, 3 + K + I));
         Y (I) := Long_Float (Dy (I) - Dy (1)) / 365.0;
      end loop;
      declare
         R : constant Scalar_Result := Xnpv (Rate, P, Dy);
         R2 : constant Scalar_Result := Npv_Dated (Rate, P, Y);
         R3 : constant Scalar_Result := Xnpv_With (Rate, P, Dy, 365.0);
         U : constant Uncertain_Result :=
           Xnpv_U (Rate, 0.0, P, [1 .. K => 0.0], Dy);
      begin
         Check ("xnpv ok", R.Err.Kind = Ok);
         Check ("xnpv value", abs (R.Value - O0) <= 64.0 * Eps * O1);
         Check ("npv_dated value", abs (R2.Value - O0) <= 64.0 * Eps * O1);
         Check ("xnpv_with equals xnpv", R3.Value = R.Value);
         Check ("xnpv_u", U.Err.Kind = Ok and then U.Value = R.Value
                and then U.Std_Dev = 0.0);
      end;
      Seen (1) := Seen (1) + 1;
   end Xnpv_Row;

   procedure Xirr_Row (Line : String) is
      K : constant Positive := Positive (Num (Line, 2));
      P : Vector (1 .. K);
      Dy : Day_Vector (1 .. K);
      Y : Vector (1 .. K);
      Root : constant Long_Float := Num (Line, 3 + 2 * K);
      Scale : constant Long_Float := Num (Line, 4 + 2 * K);
      Slope : constant Long_Float := Num (Line, 5 + 2 * K);
      X : constant Long_Float := 1.0 + Root;
      Allowed : Long_Float := Eps * Scale / abs Slope * X;
   begin
      if Allowed < Eps * X then
         Allowed := Eps * X;
      end if;
      for I in 1 .. K loop
         P (I) := Num (Line, 2 + I);
         Dy (I) := Long_Long_Integer (Num (Line, 2 + K + I));
         Y (I) := Long_Float (Dy (I) - Dy (1)) / 365.0;
      end loop;
      declare
         R : constant Scalar_Result := Xirr (P, Dy, 0.1);
         R2 : constant Scalar_Result := Irr_Dated (P, Y);
         U : constant Uncertain_Result :=
           Xirr_U (P, [1 .. K => 0.5], Dy, 0.1);
      begin
         Check ("xirr ok", R.Err.Kind = Ok);
         Check ("xirr value", abs (R.Value - Root) <= 64.0 * Allowed);
         Check ("irr_dated value", abs (R2.Value - Root) <= 64.0 * Allowed);
         Check ("xirr_u", U.Err.Kind = Ok and then U.Value = R.Value);
      end;
      Seen (2) := Seen (2) + 1;
   end Xirr_Row;

   procedure Roots_Row (Line : String) is
      P : constant Vector (1 .. 3) :=
        [Num (Line, 3), Num (Line, 4), Num (Line, 5)];
      Dy : constant Day_Vector (1 .. 3) :=
        [Long_Long_Integer (Num (Line, 6)), Long_Long_Integer (Num (Line, 7)),
         Long_Long_Integer (Num (Line, 8))];
      Count : Natural;
      Err : Error;
      Out_V : Vector (1 .. 4);
      Short : Vector (1 .. 1);
      Want : constant Natural := Natural (Num (Line, 11));
   begin
      Xirr_All (P, Dy, Num (Line, 9), Num (Line, 10), Out_V, Count, Err);
      Check ("roots ok", Err.Kind = Ok and then Count = Want);
      for I in 1 .. Count loop
         Check ("root value", abs (Out_V (I) - Num (Line, 11 + I)) <= 1.0e-13);
      end loop;
      Xirr_All (P, Dy, -0.5, 5.0, Short, Count, Err);
      Check ("short out", Err.Kind = Length_Mismatch);
      Seen (3) := Seen (3) + 1;
   end Roots_Row;

   procedure Err_Row (Line : String) is
      P : constant Vector (1 .. 3) :=
        [Num (Line, 3), Num (Line, 4), Num (Line, 5)];
      Dy : constant Day_Vector (1 .. 3) :=
        [Long_Long_Integer (Num (Line, 6)), Long_Long_Integer (Num (Line, 7)),
         Long_Long_Integer (Num (Line, 8))];
      R : constant Scalar_Result := Xirr (P, Dy, 0.1);
   begin
      Check ("no rate", R.Err.Kind = No_Solution);
      Seen (4) := Seen (4) + 1;
   end Err_Row;

   File : Ada.Text_IO.File_Type;
begin
   Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
      begin
         if Line'Length = 0 or else Line (Line'First) = '#' then
            null;
         elsif Is_Kind (Line, "xnpv") then
            Xnpv_Row (Line);
         elsif Is_Kind (Line, "xirr") then
            Xirr_Row (Line);
         elsif Is_Kind (Line, "roots") then
            Roots_Row (Line);
         elsif Is_Kind (Line, "err") then
            Err_Row (Line);
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Check ("rows replayed", Seen (1) >= 20 and then Seen (2) >= 18
          and then Seen (3) >= 1 and then Seen (4) >= 1);
   --  The check values of the Microsoft support pages.
   declare
      P  : constant Vector := [-10000.0, 2750.0, 4250.0, 3250.0, 2750.0];
      Dy : constant Day_Vector := [0, 60, 303, 411, 456];
      V  : constant Scalar_Result := Xnpv (0.09, P, Dy);
      R  : constant Scalar_Result := Xirr (P, Dy, 0.1);
      Bad : constant Scalar_Result :=
        Xnpv (0.1, [-100.0, 110.0], [10, 5]);
   begin
      Check ("page xnpv", abs (V.Value - 2086.65) < 0.005);
      Check ("page xirr", abs (R.Value - 0.373362535) < 5.0e-9);
      --  One invalid input: a day before the first day.
      Check
        ("day before first",
         Bad.Err.Kind = Invalid_Input
         and then Bad.Err.Name.Data = "day_numbers");
   end;
   --  The example of docs/ada.md: the page block must equal the output.
   declare
      P  : constant Vector := [-10000.0, 2750.0, 4250.0, 3250.0, 2750.0];
      Dy : constant Day_Vector := [0, 60, 303, 411, 456];
      V  : constant Scalar_Result := Xnpv (0.09, P, Dy);
      R  : constant Scalar_Result := Xirr (P, Dy, 0.1);
      function Six (X : Long_Float) return String is
         package F_IO is new Ada.Text_IO.Float_IO (Long_Float);
         Buf : String (1 .. 24);
      begin
         F_IO.Put (Buf, X, Aft => 6, Exp => 0);
         return Ada.Strings.Fixed.Trim (Buf, Ada.Strings.Both);
      end Six;
      Marker : constant String := "<!-- expected output of the dated example -->";
      Page : Ada.Text_IO.File_Type;
      Seen_Marker : Boolean := False;
      Matched : Natural := 0;
   begin
      Ada.Text_IO.Open (Page, Ada.Text_IO.In_File, "../../docs/ada.md");
      while not Ada.Text_IO.End_Of_File (Page) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (Page);
         begin
            if Line = Marker then
               Seen_Marker := True;
            elsif Seen_Marker and then Line = "dated xnpv " & Six (V.Value) then
               Matched := Matched + 1;
            elsif Seen_Marker and then Line = "dated xirr " & Six (R.Value) then
               Matched := Matched + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (Page);
      Check ("page example", Seen_Marker and then Matched = 2);
   end;
   if Failures = 0 then
      Ada.Text_IO.Put_Line ("dated_checks: OK");
   else
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Dated_Checks;
