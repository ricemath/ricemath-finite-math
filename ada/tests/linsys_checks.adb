with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Maps;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Finite_Math.Linsys;
procedure Linsys_Checks (Path : String) is
   use Ricemath_Finite_Math;
   package L is new Ricemath_Finite_Math.Linsys (Real);
   function Part (S : String; N : Positive) return String
   is (Fixture_Reader.Field (Ada.Strings.Fixed.Translate (S,
     Ada.Strings.Maps.To_Mapping (",", [ASCII.HT])), N));
   function Num (S : String) return Long_Float is
      Found : Boolean;
   begin
      return Fixture_Reader.Parse_Float (S, Found);
   end Num;
   --  Given pivot boundaries, when solved, then only solve/inverse use I7.
   procedure Edges is
      T : constant Real := 2.0 * Real'Epsilon;
      A : L.Vector := [1.0, 0.0, 0.0, T];
      W, O : L.Vector (5 .. 8);
      X : L.Vector (3 .. 4);
      Z : L.Vector (1 .. 0);
      E : Error;
      D : Real;
      Sizes : constant array (1 .. 2) of Natural := [0, Natural'Last];
      Nan : constant Real := Real (Num ("nan"));
   begin
      L.Determinant (2, A, W, D, E);
      Assert (E.Kind = Ok and then D = T, "determinant ignores I7");
      L.Solve (2, A, [1.0, 1.0], X, W, E);
      Assert (E.Kind = Singular, "solve threshold equality");
      L.Inverse (2, A, O, W, E);
      Assert (E.Kind = Singular, "inverse threshold equality");
      A (3) := T * 2.0;
      L.Solve (2, A, [1.0, 1.0], X, W, E);
      Assert (E.Kind = Ok, "above threshold solve");
      L.Inverse (2, A, O, W, E);
      Assert (E.Kind = Ok, "above threshold inverse");
      A (3) := 0.0;
      L.Determinant (2, A, W, D, E);
      Assert (E.Kind = Ok and then D = 0.0, "zero pivot");
      for N of Sizes loop
         L.Determinant (N, Z, Z, D, E);
         Assert (E.Kind = Invalid_Input and then E.Name.Data = "n", "det dimension");
         L.Solve (N, Z, Z, Z, Z, E);
         Assert (E.Kind = Invalid_Input and then E.Name.Data = "n", "solve dimension");
         L.Inverse (N, Z, Z, Z, E);
         Assert (E.Kind = Invalid_Input and then E.Name.Data = "n", "inverse dimension");
      end loop;
      L.Solve (1, [Nan], Z, Z, Z, E);
      Assert (E.Kind = Length_Mismatch and then E.Slice.Data = "work", "lengths before values");
      L.Determinant (1, [Nan], W (5 .. 5), D, E);
      Assert (E.Kind = Invalid_Input and then E.Name.Data = "a", "finite input");
      W := [others => Nan];
      L.Determinant (1, [1.0], W (5 .. 5), D, E);
      Assert (E.Kind = Ok and then D = 1.0, "scratch ignored");
      L.Inverse (1, [T * T], O (5 .. 5), W (5 .. 5), E);
      Assert (E.Kind = Ok, "small invertible scalar");
   end Edges;
   Rows, Errors : Natural := 0;
   --  Given fixture rows, when replayed, then O/X bounds and residuals hold.
   procedure Row (Line : String) is
      function F (N : Positive) return String is (Fixture_Reader.Field (Line, N));
      Name : constant String := F (1);
      V : L.Vector (1 .. 100);
      Count, Len : Natural := 1;
      E : Error;
      W, Y : L.Vector (1 .. 100);
      N, Size : Natural;
      Sum, Scale, Target : Long_Float;
   begin
      if Name not in "determinant" | "solve" | "inverse" then return; end if;
      for C of F (4) loop
         if C = ',' then Count := Count + 1; end if;
      end loop;
      for I in 1 .. Count loop V (I) := Real (Num (Part (F (4), I))); end loop;
      N := Natural (V (1)); Size := N * N;
      if Name = "determinant" then
         L.Determinant (N, V (2 .. Count), W (1 .. Size), Y (1), E);
      elsif Name = "solve" then
         Len := N;
         L.Solve (N, V (2 .. Natural'Min (Count, Size + 1)),
           V (Natural'Min (Count, Size + 1) + 1 .. Count), Y (1 .. Len), W (1 .. Size), E);
      else
         Len := Size;
         L.Inverse (N, V (2 .. Count), Y (1 .. Len), W (1 .. Size), E);
      end if;
      Rows := Rows + 1;
      if F (5)'Length >= 4 and then F (5) (F (5)'First .. F (5)'First + 3) = "err:" then
         Errors := Errors + 1;
         Assert (F (5) = "err:" & (case E.Kind is
           when Invalid_Input => "InvalidInput:" & E.Name.Data,
           when Length_Mismatch => "LengthMismatch:" & E.Slice.Data,
           when Singular => "Singular", when No_Value => "NoValue", when others => "unexpected"), Name & F (2));
         return;
      end if;
      Assert (E.Kind = Ok, Name & F (2) & Message (E));
      for I in 1 .. Len loop
         Assert (Fixture_Reader.Within (Long_Float (Y (I)), Num (Part (F (5), I)),
           Num (F (7)), Long_Float (Real'Epsilon), Num (Part (F (6), I))), Name & F (2) & I'Image);
         if F (9) /= "-" then
            Assert (Fixture_Reader.Within (Long_Float (Y (I)), Num (Part (F (9), I)),
              Num (F (7)), Long_Float (Real'Epsilon), Num (Part (F (6), I)),
              abs (Num (Part (F (9), I)) - Num (Part (F (5), I)))), "route X");
         end if;
      end loop;
      if Name = "determinant" then return; end if;
      for I in 0 .. N - 1 loop
         for J in 0 .. (if Name = "inverse" then N - 1 else 0) loop
            Sum := 0.0; Scale := 0.0;
            for K in 0 .. N - 1 loop
               Target := Long_Float (V (2 + I * N + K)) * Long_Float (Y (1 + (if Name = "inverse" then K * N + J else K)));
               Sum := Sum + Target; Scale := Scale + abs Target;
            end loop;
            Target := (if Name = "inverse" then (if I = J then 1.0 else 0.0) else Long_Float (V (2 + Size + I)));
            if Name = "solve" then Scale := Scale + abs Target; end if;
            Assert (abs (Sum - Target) <= 4.0 * Num (F (7)) * Long_Float (Real'Epsilon) * Scale, "residual");
         end loop;
      end loop;
   end Row;
   File : Ada.Text_IO.File_Type;
begin
   Edges;
   Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
      begin
         if Line'Length > 0 and then Line (Line'First) /= '#' and then Fixture_Reader.Field (Line, 1) /= "function" then Row (Line); end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Assert (Rows = 83 and then Errors = 12, "all linear-system rows");
end Linsys_Checks;
