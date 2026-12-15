with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Maps;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Finite_Math.Annuity;
with Ricemath_Finite_Math.Cash_Flows;
procedure Cash_Annuity_Checks (Path : String) is
   use Ricemath_Finite_Math;
   use AUnit.Assertions;
   package A is new Ricemath_Finite_Math.Annuity (Real);
   package C is new Ricemath_Finite_Math.Cash_Flows (Real);
   Rows, Errors : Natural := 0;
   function Num (S : String) return Long_Float is
      Found : Boolean;
   begin
      return Fixture_Reader.Parse_Float (S, Found);
   end Num;
   function Part (S : String; N : Positive) return String
   is (Fixture_Reader.Field (Ada.Strings.Fixed.Translate (S,
     Ada.Strings.Maps.To_Mapping (",", [ASCII.HT])), N));
   procedure Evaluate (Name : String; V : C.Vector; W : When_Kind;
     Y : out Real; E : out Error) is
   begin
      if Name = "npv" then
         declare
            R : constant C.Scalar_Result := C.Npv (V (1), V (2 .. V'Last));
         begin Y := R.Value; E := R.Err; end;
      elsif Name = "irr" then
         declare
            R : constant C.Scalar_Result := C.Irr (V);
         begin Y := R.Value; E := R.Err; end;
      elsif Name = "mirr" then
         declare
            R : constant C.Scalar_Result := C.Mirr (V (3 .. V'Last), V (1), V (2));
         begin Y := R.Value; E := R.Err; end;
      else
         declare
            R : constant A.Scalar_Result :=
              (if Name = "annuity_pv" then A.Annuity_Pv (V (1), V (2), V (3), W)
               elsif Name = "annuity_fv" then A.Annuity_Fv (V (1), V (2), V (3), W)
               elsif Name = "growing_annuity_pv" then
                 A.Growing_Annuity_Pv (V (1), V (2), V (3), V (4))
               elsif Name = "perpetuity" then A.Perpetuity (V (1), V (2), W)
               elsif Name = "growing_perpetuity" then
                 A.Growing_Perpetuity (V (1), V (2), V (3))
               else A.Sinking_Fund_Payment (V (1), V (2), V (3), W));
         begin Y := R.Value; E := R.Err; end;
      end if;
   end Evaluate;
   procedure Row (Line : String) is
      function F (N : Positive) return String is (Fixture_Reader.Field (Line, N));
      Name : constant String := F (1);
      Args : constant String := F (4);
      V : C.Vector (1 .. 100);
      N : Positive := 1;
      Y : Real;
      E : Error;
   begin
      if Name not in "annuity_pv" | "annuity_fv" | "growing_annuity_pv"
        | "perpetuity" | "growing_perpetuity" | "sinking_fund_payment"
        | "npv" | "irr" | "mirr" then return; end if;
      Rows := Rows + 1;
      for Ch of Args loop
         if Ch = ',' then N := N + 1; end if;
      end loop;
      for I in 1 .. N loop V (I) := Real (Num (Part (Args, I))); end loop;
      Evaluate (Name, V (1 .. N),
        (if F (3) = "begin" then Begin_Of_Period else End_Of_Period), Y, E);
      if F (5)'Length > 4 and then F (5) (1 .. 4) = "err:" then
         Errors := Errors + 1;
         declare
            Kind : constant String := (case E.Kind is
              when Invalid_Input => "InvalidInput:" & E.Name.Data,
              when No_Value => "NoValue", when No_Solution => "NoSolution",
              when others => "unexpected");
         begin Assert (F (5) = "err:" & Kind, Name & F (2) & Message (E)); end;
      else
         Assert (E.Kind = Ok, Name & F (2) & Message (E));
         Assert (Fixture_Reader.Within (Long_Float (Y), Num (F (5)),
           Num (F (7)), Long_Float (Real'Epsilon), Num (F (6))),
           Name & F (2) & " fixture value" & Long_Float'Image (Long_Float (Y)));
      end if;
   end Row;
   File : Ada.Text_IO.File_Type;
begin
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
   Assert (Rows >= 300 and then Errors >= 20, "fixture coverage");
end Cash_Annuity_Checks;
