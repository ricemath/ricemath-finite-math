with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Maps;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Finite_Math.Markov;
procedure Markov_Checks (Path : String) is
   use Ricemath_Finite_Math;
   package M is new Ricemath_Finite_Math.Markov (Real);
   function Part (S : String; N : Positive) return String
   is (Fixture_Reader.Field (Ada.Strings.Fixed.Translate (S,
     Ada.Strings.Maps.To_Mapping (",", [ASCII.HT])), N));
   function Num (S : String) return Long_Float is
      Found : Boolean;
   begin
      return Fixture_Reader.Parse_Float (S, Found);
   end Num;
   function Kind_Text (E : Error) return String
   is (case E.Kind is
         when Invalid_Input => "InvalidInput:" & E.Name.Data,
         when Length_Mismatch => "LengthMismatch:" & E.Slice.Data,
         when Singular => "Singular", when No_Value => "NoValue",
         when others => "unexpected");
   --  Given edge inputs of the Rust tests, when run, then the same kinds.
   procedure Edges is
      Nan : constant Real := Real (Num ("nan"));
      Big : constant Real := Real'Last;
      Z   : M.Vector (1 .. 0);
      O   : M.Vector (1 .. 1) := [Nan];
      W   : M.Vector (1 .. 3) := [others => Nan];
      E   : Error;
      B   : Boolean;
      Sizes : constant array (1 .. 2) of Natural := [0, Natural'Last];
   begin
      for N of Sizes loop
         M.Is_Row_Stochastic (N, Z, 0.0, B, E);
         Assert (E.Kind = Invalid_Input and then E.Name.Data = "n", "dim 1");
         M.Distribution_After (N, Z, Z, 0, Z, Z, E);
         Assert (E.Kind = Invalid_Input and then E.Name.Data = "n", "dim 2");
         M.Stationary_Distribution (N, Z, Z, Z, E);
         Assert (E.Kind = Invalid_Input and then E.Name.Data = "n", "dim 3");
      end loop;
      M.Is_Row_Stochastic (1, [1.0], 0.0, B, E);
      Assert (E.Kind = Ok and then B, "one state");
      M.Is_Row_Stochastic (1, [-1.0], 4.0, B, E);
      Assert (E.Kind = Ok and then not B, "negative entry");
      M.Is_Row_Stochastic (1, [Nan], 0.0, B, E);
      Assert (E.Kind = Invalid_Input and then E.Name.Data = "p", "nan p");
      M.Is_Row_Stochastic (1, [1.0], Nan, B, E);
      Assert (E.Kind = Invalid_Input and then E.Name.Data = "tol", "nan tol");
      M.Distribution_After (1, [-1.0], [2.0], 0, O, W (1 .. 1), E);
      Assert (E.Kind = Ok and then O (1) = 2.0, "zero steps");
      M.Distribution_After (1, [-1.0], [2.0], 1, O, W (1 .. 1), E);
      Assert (E.Kind = Ok and then O (1) = -2.0, "one step");
      M.Distribution_After (1, [1.0], [Nan], 0, O, W (1 .. 1), E);
      Assert (E.Kind = Invalid_Input and then E.Name.Data = "start", "nan start");
      M.Distribution_After (1, [Big], [Big], 1, O, W (1 .. 1), E);
      Assert (E.Kind = No_Value, "overflow");
      M.Distribution_After (1, [1.0], [1.0], 0, O, Z, E);
      Assert (E.Kind = Length_Mismatch and then E.Slice.Data = "work", "work length");
      W := [others => Nan];
      M.Stationary_Distribution (1, [1.0], O, W, E);
      Assert (E.Kind = Ok and then O (1) = 1.0, "stationary one state");
      M.Stationary_Distribution (1, [Nan], O, W, E);
      Assert (E.Kind = Invalid_Input and then E.Name.Data = "p", "stationary nan");
      M.Stationary_Distribution (1, [1.0], O, W (1 .. 2), E);
      Assert (E.Kind = Length_Mismatch and then E.Slice.Data = "work", "stationary work");
   end Edges;
   Rows, Errors : Natural := 0;
   --  Given fixture rows, when replayed, then values meet the row bound.
   procedure Row (Line : String) is
      function F (N : Positive) return String is (Fixture_Reader.Field (Line, N));
      Name : constant String := F (1);
      V, W, Y : M.Vector (1 .. 200);
      Count, N, Size : Natural;
      E : Error;
      B : Boolean := False;
      Len : Natural := 1;
   begin
      if Name not in "is_row_stochastic" | "distribution_after" | "stationary_distribution"
      then return; end if;
      Count := 1 + Ada.Strings.Fixed.Count (F (4), ",");
      for I in 1 .. Count loop V (I) := Real (Num (Part (F (4), I))); end loop;
      N := Natural (V (1)); Size := N * N;
      if Name = "is_row_stochastic" then
         M.Is_Row_Stochastic (N, V (3 .. Count), V (2), B, E);
      elsif Name = "distribution_after" then
         Len := N;
         M.Distribution_After (N, V (3 .. Natural'Min (Count, Size + 2)),
           V (Natural'Min (Count, Size + 2) + 1 .. Count), Natural (V (2)),
           Y (1 .. N), W (1 .. N), E);
      else
         Len := N;
         M.Stationary_Distribution (N, V (2 .. Count), Y (1 .. N),
           W (1 .. Natural'Min (200, 2 * Size + N)), E);
      end if;
      Rows := Rows + 1;
      if F (5)'Length >= 4 and then F (5) (F (5)'First .. F (5)'First + 3) = "err:" then
         Errors := Errors + 1;
         Assert (F (5) = "err:" & Kind_Text (E), Name & F (2));
         return;
      end if;
      Assert (E.Kind = Ok, Name & F (2) & Message (E));
      if Name = "is_row_stochastic" then
         Assert (B = (Num (F (5)) = 1.0), Name & F (2));
         return;
      end if;
      for I in 1 .. Len loop
         Assert (Fixture_Reader.Within (Long_Float (Y (I)), Num (Part (F (5), I)),
           Num (F (7)), Long_Float (Real'Model_Epsilon), Num (Part (F (6), I))),
           Name & F (2) & I'Image);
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
         if Line'Length > 0 and then Line (Line'First) /= '#'
           and then Fixture_Reader.Field (Line, 1) /= "function" then Row (Line); end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Assert (Rows = 86 and then Errors = 7, "all Markov rows");
end Markov_Checks;
