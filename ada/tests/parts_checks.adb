with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Maps;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Finite_Math.Matrix;
with Ricemath_Finite_Math.Payment_Parts;
--  Replays add, multiply, power, ipmt and ppmt rows, and ports the Rust
--  doc examples and edge cases of src/matrix.rs and src/payment_parts.rs.
procedure Parts_Checks (Path : String) is
   use Ricemath_Finite_Math;
   package M is new Ricemath_Finite_Math.Matrix (Real);
   use type M.Vector;
   package P is new Ricemath_Finite_Math.Payment_Parts (Real);
   function Part (S : String; N : Positive) return String
   is (if Ada.Strings.Fixed.Index (S, ",") = 0 then S else Fixture_Reader.Field
     (Ada.Strings.Fixed.Translate (S,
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
         when No_Solution => "NoSolution", when Ok => "Ok");
   Nan : constant Real := Real (Num ("nan"));
   --  Given the doc examples and edge inputs, when run, then the Rust
   --  results and error names come back.
   procedure Edges is
      E : Error;
      O : M.Vector (1 .. 4) := [others => 7.0];
      W : M.Vector (1 .. 8) := [others => Nan];
      R : P.Scalar_Result;
   begin
      M.Add (1, 1, [2.0], [3.0], O (1 .. 1), E);
      Assert (E.Kind = Ok and then O (1) = 5.0, "add example");
      M.Multiply (1, 2, 1, [2.0, 3.0], [4.0, 5.0], O (1 .. 1), E);
      Assert (E.Kind = Ok and then O (1) = 23.0, "multiply example");
      M.Power (2, [2.0, 0.0, 0.0, 3.0], 0, O, W, E);
      Assert (E.Kind = Ok and then O = [1.0, 0.0, 0.0, 1.0], "identity");
      M.Power (2, [Nan, 0.0, 0.0, 3.0], 0, O, W, E);
      Assert (Kind_Text (E) = "InvalidInput:a", "zero power checks a");
      M.Add (Natural'Last, 2, [1.0], [1.0], O, E);
      Assert (Kind_Text (E) = "InvalidInput:rows", "size overflow");
      M.Add (0, 0, [1.0], [1.0], O, E);
      Assert (Kind_Text (E) = "InvalidInput:rows", "rows first");
      M.Add (1, 1, [1.0], [1.0], O (1 .. 2), E);
      Assert (Kind_Text (E) = "LengthMismatch:out", "out length");
      M.Add (1, 1, [Nan], [1.0, 2.0], O (1 .. 1), E);
      Assert (Kind_Text (E) = "LengthMismatch:b", "lengths before values");
      M.Multiply (1, 1, 1, [Real'Last], [2.0], O (1 .. 1), E);
      Assert (Kind_Text (E) = "NoValue", "product overflow");
      M.Power (1, [2.0], 4000, O (1 .. 1), W (1 .. 2), E);
      Assert (Kind_Text (E) = "NoValue", "power overflow");
      R := P.Ipmt (0.01, 1, 12.0, 1000.0, 0.0, Begin_Of_Period);
      Assert (R.Err.Kind = Ok and then R.Value = 0.0, "ipmt example");
      R := P.Ppmt (0.0, 1, 10.0, 1000.0, 0.0, End_Of_Period);
      Assert (R.Err.Kind = Ok and then R.Value = -100.0, "ppmt example");
      R := P.Ipmt (Nan, 0, 0.0, Nan, Nan, End_Of_Period);
      Assert (Kind_Text (R.Err) = "InvalidInput:rate", "rate first");
      R := P.Ppmt (0.01, 1, 12.0, 1.0, Nan, End_Of_Period);
      Assert (Kind_Text (R.Err) = "InvalidInput:fv", "fv before per");
      R := P.Ppmt (0.01, 13, 12.0, 1.0, 1.0, End_Of_Period);
      Assert (Kind_Text (R.Err) = "InvalidInput:per", "per above nper");
      R := P.Ipmt (0.01, P.Numbers.Count'Last, 1.0e20, 1.0, 1.0, End_Of_Period);
      Assert (R.Err.Kind /= Invalid_Input, "per holds the full u32 range");
   end Edges;
   Rows, Errors : Natural := 0;
   procedure Row (Line : String) is
      function F (N : Positive) return String is (Fixture_Reader.Field (Line, N));
      Name : constant String := F (1);
      V : M.Vector (1 .. 100);
      Count, Len, N : Natural := 1;
      --  The values V (Lo .. Hi) that exist, as a vector.
      function Take (Lo, Hi : Natural) return M.Vector
      is (if Lo > Hi or else Lo > Count then M.Vector'[]
          else V (Lo .. Natural'Min (Hi, Count)));
      Y, Work : M.Vector (1 .. 100);
      E : Error;
      S : P.Scalar_Result;
      Timing : constant When_Kind := (if F (3) = "begin" then Begin_Of_Period else End_Of_Period);
   begin
      if Name not in "add" | "multiply" | "power" | "ipmt" | "ppmt" then return; end if;
      Count := 1 + Ada.Strings.Fixed.Count (F (4), ",");
      for I in 1 .. Count loop V (I) := Real (Num (Part (F (4), I))); end loop;
      Rows := Rows + 1;
      if Name = "add" then
         N := Natural (V (1)) * Natural (V (2)); Len := N;
         M.Add (Natural (V (1)), Natural (V (2)), Take (3, 2 + N), Take (3 + N, Count), Y (1 .. N), E);
      elsif Name = "multiply" then
         Len := Natural (V (1)) * Natural (V (3));
         N := Natural (V (1)) * Natural (V (2));
         M.Multiply (Natural (V (1)), Natural (V (2)), Natural (V (3)),
           Take (4, 3 + N), Take (4 + N, Count), Y (1 .. Len), E);
      elsif Name = "power" then
         N := Natural (V (1)); Len := N * N;
         M.Power (N, Take (3, Count), M.Exponent (V (2)), Y (1 .. Len), Work (1 .. 2 * Len), E);
      else
         Len := 1;
         S := (if Name = "ipmt" then P.Ipmt (V (1), P.Numbers.Count (V (2)), V (3), V (4), V (5), Timing)
               else P.Ppmt (V (1), P.Numbers.Count (V (2)), V (3), V (4), V (5), Timing));
         Y (1) := S.Value; E := S.Err;
      end if;
      if F (5)'Length >= 4 and then F (5) (F (5)'First .. F (5)'First + 3) = "err:" then
         Errors := Errors + 1;
         Assert (F (5) = "err:" & Kind_Text (E), Name & F (2));
         return;
      end if;
      Assert (E.Kind = Ok, Name & F (2) & Message (E));
      for I in 1 .. Len loop
         Assert (Fixture_Reader.Within (Long_Float (Y (I)), Num (Part (F (5), I)),
           Num (F (7)), Long_Float (Real'Model_Epsilon), Num (Part (F (6), I))), Name & F (2) & I'Image);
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
   Assert (Rows = 221 and then Errors = 16, "all matrix and payment-part rows" & Rows'Image & Errors'Image);
end Parts_Checks;
