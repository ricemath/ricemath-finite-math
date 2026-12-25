with Ada.Command_Line;
with Ada.Text_IO;
with Fixture_Reader;
with Ricemath_Finite_Math; use Ricemath_Finite_Math;
with Ricemath_Finite_Math.Bonds;
with Ricemath_Finite_Math.Daycount;

--  Replay of tests/fixtures/bonds.tsv and daycount.tsv for Long_Float, with
--  the bounds of the Rust tests, and one invalid input for each function.
procedure Bonds_Checks is
   package B is new Ricemath_Finite_Math.Bonds (Long_Float);
   package D is new Ricemath_Finite_Math.Daycount (Long_Float);
   Eps      : constant Long_Float := 2.0 ** (-52);
   Failures : Natural := 0;
   Rows     : Natural := 0;

   procedure Check (Name : String; Ok : Boolean) is
   begin
      if not Ok then
         Failures := Failures + 1;
         if Failures < 20 then
            Ada.Text_IO.Put_Line ("FAIL: " & Name);
         end if;
      end if;
   end Check;

   function Num (S : String) return Long_Float is
      Found : Boolean;
   begin
      return Fixture_Reader.Parse_Float (S, Found);
   end Num;

   function Int (S : String) return Integer is (Integer (Num (S)));

   function Rel (Y, O : Long_Float) return Long_Float
   is (abs (Y - O) / Long_Float'Max (abs O, 1.0e-300));

   function Prefix (Line, Kind : String) return Boolean
   is (Line'Length > Kind'Length
       and then Line (Line'First .. Line'First + Kind'Length) = Kind & ASCII.HT);

   --  Whole-number fraction "n/d" or "n" in Text equals N / Dn.
   function Same_Fraction
     (Text : String; N, Dn : Long_Long_Integer) return Boolean
   is
      Slash : Natural := 0;
   begin
      for I in Text'Range loop
         if Text (I) = '/' then
            Slash := I;
         end if;
      end loop;
      if Slash = 0 then
         return Long_Long_Integer'Value (Text) * Dn = N;
      end if;
      return
        Long_Long_Integer'Value (Text (Text'First .. Slash - 1)) * Dn
        = N * Long_Long_Integer'Value (Text (Slash + 1 .. Text'Last));
   end Same_Fraction;

   function Frac_Value (Text : String) return Long_Float is
   begin
      for I in Text'Range loop
         if Text (I) = '/' then
            return Long_Float'Value (Text (Text'First .. I - 1))
              / Long_Float'Value (Text (I + 1 .. Text'Last));
         end if;
      end loop;
      return Long_Float'Value (Text);
   end Frac_Value;

   function Day (Line : String; First : Positive) return D.Date
   is (Year  => Int (Fixture_Reader.Field (Line, First)),
       Month => Natural (Int (Fixture_Reader.Field (Line, First + 1))),
       Day   => Natural (Int (Fixture_Reader.Field (Line, First + 2))));

   procedure Bond_Row (Line : String) is
      function F (N : Positive) return String
      is (Fixture_Reader.Field (Line, N));
      Kind : constant String := F (1);
      Bd   : B.Bond;
   begin
      if Kind = "zero" then
         declare
            Face  : constant Long_Float := Num (F (2));
            Freq  : constant B.Count := B.Count (Int (F (3)));
            Years : constant Long_Float := Num (F (4));
            P     : constant B.Scalar_Result :=
              B.Zero_Coupon_Price (Face, Num (F (5)), Freq, Years);
            Y     : constant B.Scalar_Result :=
              B.Zero_Coupon_Yield (Num (F (6)), Face, Freq, Years);
         begin
            Check ("zero price ok", P.Err.Kind = Ok);
            Check ("zero price", Rel (P.Value, Num (F (6))) <= 16.0 * Eps);
            Check ("zero yield ok", Y.Err.Kind = Ok);
            Check
              ("zero yield",
               abs (Y.Value - Num (F (7)))
               <= 16.0 * Eps * (abs Num (F (7)) + 1.0 / Years));
         end;
         Rows := Rows + 1;
         return;
      end if;
      if Kind not in "price" | "yield" then
         return;
      end if;
      Bd :=
        (Face => Num (F (2)), Coupon_Rate => Num (F (3)),
         Frequency => B.Count (Int (F (4))), Periods => B.Count (Int (F (5))),
         Redemption => Num (F (6)), Next_Coupon_Fraction => Num (F (7)));
      Rows := Rows + 1;
      if Kind = "price" then
         declare
            Yr : constant Long_Float := Num (F (8));
            P  : constant B.Price_Result := B.Bond_Price (Bd, Yr);
            Du : constant B.Duration_Result := B.Bond_Duration (Bd, Yr);
         begin
            Check ("price ok", P.Err.Kind = Ok and Du.Err.Kind = Ok);
            Check ("dirty", Rel (P.Dirty, Num (F (9))) <= 16.0 * Eps);
            Check
              ("accrued",
               abs (P.Accrued - Num (F (10)))
               <= 16.0 * Eps * Long_Float'Max (abs Num (F (10)), 1.0e-300));
            Check ("clean", Rel (P.Clean, Num (F (11))) <= 16.0 * Eps);
            Check ("macaulay", Rel (Du.Macaulay, Num (F (12))) <= 256.0 * Eps);
            Check ("modified", Rel (Du.Modified, Num (F (13))) <= 256.0 * Eps);
            Check ("convexity", Rel (Du.Convexity, Num (F (14))) <= 256.0 * Eps);
            Check
              ("bp change",
               Rel (Du.Price_Change_1bp, Num (F (15))) <= 256.0 * Eps);
         end;
      else
         declare
            Want : constant Long_Float := Num (F (9));
            Y    : constant B.Scalar_Result :=
              B.Bond_Yield (Num (F (8)), Bd);
            Du   : constant B.Duration_Result := B.Bond_Duration (Bd, Want);
         begin
            Check ("yield ok", Y.Err.Kind = Ok);
            Check
              ("yield",
               abs (Y.Value - Want)
               <= 16.0 * Eps * (abs Want + 1.0 / Du.Modified));
         end;
      end if;
   end Bond_Row;

   procedure Day_Row (Line : String) is
      function F (N : Positive) return String
      is (Fixture_Reader.Field (Line, N));
      S  : constant D.Date := Day (Line, 2);
      E  : constant D.Date := Day (Line, 5);
   begin
      if Prefix (Line, "pair") then
         declare
            Dy : constant D.Days_Result := D.Days_Between (S, E);
         begin
            Check ("days", Dy.Err.Kind = Ok and then Dy.Days = Long_Long_Integer'Value (F (8)));
            for M in D.Convention'First .. D.Actual_Actual_Isda loop
               declare
                  R : constant D.Factor_Result := D.Day_Count_Factor (S, E, M);
                  Text : constant String := F (9 + D.Convention'Pos (M));
                  Exact : constant Long_Float := Frac_Value (Text);
               begin
                  Check ("pair ok", R.Err.Kind = Ok);
                  Check
                    ("pair fraction " & Text,
                     Same_Fraction (Text, R.Numerator, R.Denominator));
                  Check
                    ("pair factor " & Text,
                     abs (R.Factor - Exact) <= 4.0 * Eps * abs Exact);
               end;
            end loop;
         end;
      else
         declare
            Ic : constant D.Icma_Period :=
              (Present => True, Next_Coupon => Day (Line, 8),
               Frequency => D.Count (Int (F (11))));
            R  : constant D.Factor_Result :=
              D.Day_Count_Factor (S, E, D.Actual_Actual_Icma, Ic);
            Exact : constant Long_Float := Frac_Value (F (12));
         begin
            Check ("icma ok", R.Err.Kind = Ok);
            Check
              ("icma fraction", Same_Fraction (F (12), R.Numerator, R.Denominator));
            Check ("icma factor", abs (R.Factor - Exact) <= 4.0 * Eps * abs Exact);
         end;
      end if;
      Rows := Rows + 1;
   end Day_Row;

   procedure Replay (Path : String; Day_File : Boolean) is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               if Day_File then
                  if Prefix (Line, "pair") or else Prefix (Line, "icma") then
                     Day_Row (Line);
                  end if;
               else
                  Bond_Row (Line);
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   end Replay;

   --  One invalid input for each function gives Invalid_Input.
   procedure Invalid_Inputs is
      Good : constant B.Bond := (100.0, 0.05, 2, 10, 100.0, 1.0);
      Bad  : constant B.Bond := (-1.0, 0.05, 2, 10, 100.0, 1.0);
      Day1 : constant D.Date := (2020, 1, 1);
   begin
      Check ("price", B.Bond_Price (Bad, 0.04).Err.Kind = Invalid_Input);
      Check ("yield", B.Bond_Yield (-5.0, Good).Err.Kind = Invalid_Input);
      Check ("duration", B.Bond_Duration (Bad, 0.04).Err.Kind = Invalid_Input);
      Check
        ("zero price",
         B.Zero_Coupon_Price (100.0, 0.04, 0, 5.0).Err.Kind = Invalid_Input);
      Check
        ("zero yield",
         B.Zero_Coupon_Yield (-1.0, 100.0, 2, 5.0).Err.Kind = Invalid_Input);
      Check
        ("days",
         D.Days_Between (Day1, (2021, 2, 30)).Err.Kind = Invalid_Input);
      Check
        ("factor",
         D.Day_Count_Factor (Day1, (2021, 13, 1), D.Actual_360).Err.Kind
         = Invalid_Input);
      Check ("leap", D.Is_Leap_Year (2000) and not D.Is_Leap_Year (1900));
   end Invalid_Inputs;
begin
   Replay ("../../tests/fixtures/bonds.tsv", False);
   Replay ("../../tests/fixtures/daycount.tsv", True);
   Invalid_Inputs;
   Check ("rows replayed", Rows > 2500);
   if Failures > 0 then
      Ada.Text_IO.Put_Line ("bonds_checks: failures" & Failures'Image);
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   else
      Ada.Text_IO.Put_Line ("bonds_checks: ok, rows" & Rows'Image);
   end if;
end Bonds_Checks;
