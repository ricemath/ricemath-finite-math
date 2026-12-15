with Ada.Text_IO;
with Ada.Numerics.Generic_Elementary_Functions;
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
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Types is new Ricemath_Finite_Math.Types (Real);
   Rows, Errors : Natural := 0;
   type Group is (Pv, Fv, Growing, Level_Forever, Growing_Forever, Fund,
     Present, Internal, Modified);
   Counts : array (Group) of Natural := [others => 0];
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
   type Integer_Array is array (Positive range <>) of Integer;
   procedure Annuity_Property (Name : String; V : C.Vector; W : When_Kind;
     Y : Real; Bound : Long_Float) is
      R : A.Scalar_Result;
      Expected, Previous : Real := 0.0;
   begin
      if Name = "annuity_pv" then
         --  Period-by-period discounting is independent of the closed form.
         if V (2) > 100.0 or else V (2) /= Real'Truncation (V (2)) then return; end if;
         for I in 1 .. Natural (V (2)) loop
            Expected := Expected + V (3) * Math.Exp
              (-(Real (I) - Types.Factor (W)) * A.Numbers.Log_One_Plus (V (1)));
         end loop;
      elsif Name = "annuity_fv" then
         if V (1) < 0.0 then
            R := A.Annuity_Pv (-V (1) / (1.0 + V (1)), V (2), V (3),
              (if W = End_Of_Period then Begin_Of_Period else End_Of_Period));
            Expected := R.Value;
         else
            R := A.Annuity_Pv (V (1), V (2), V (3), W);
            Expected := R.Value * Math.Exp (V (2) * A.Numbers.Log_One_Plus (V (1)));
         end if;
         Assert (R.Err.Kind = Ok, "FV from PV");
      elsif Name = "growing_annuity_pv" and then V (2) = 0.0 then
         R := A.Annuity_Pv (V (1), V (3), V (4), End_Of_Period);
         Expected := R.Value;
      elsif Name = "growing_perpetuity" then
         R := A.Growing_Perpetuity (V (1), 0.0, V (3));
         Expected := A.Perpetuity (V (1), V (3), End_Of_Period).Value;
         Assert (abs Long_Float (R.Value - Expected) <= Bound, "zero growth");
         return;
      elsif Name = "perpetuity" then
         for N of Integer_Array'[10, 100, 1000] loop
            R := A.Annuity_Pv (V (1), Real (N), V (2), W);
            Assert (abs R.Value >= abs Previous, "perpetuity monotonic");
            Assert (abs Long_Float (R.Value) <= abs Long_Float (Y) + Bound,
              "perpetuity limit");
            Previous := R.Value;
         end loop;
         return;
      elsif Name = "sinking_fund_payment" then
         if Y = 0.0 then return; end if;
         R := A.Annuity_Fv (V (1), V (2), Y, W);
         Assert (R.Err.Kind = Ok and then abs Long_Float (R.Value - V (3))
           <= Bound * abs Long_Float (V (3) / Y), "sinking inverse");
         return;
      else return;
      end if;
      Assert (abs Long_Float (Y - Expected) <= Bound, Name & " property");
   end Annuity_Property;
   procedure Cash_Property (Name : String; V : C.Vector; Y : Real;
     K, Scale : Long_Float) is
      R, Back : C.Scalar_Result;
      Sum : Real := 0.0;
      Bound : constant Long_Float := 4.0 * K * Long_Float (Real'Epsilon);
      Changes : Natural := 0;
      Previous : Real := 0.0;
   begin
      if Name = "irr" then
         R := C.Npv (Y, V);
         for I in V'Range loop
            Sum := Sum + abs V (I) * Math.Exp
              (-Real (I - V'First) * C.Numbers.Log_One_Plus (Y));
         end loop;
         Assert (R.Err.Kind = Ok and then abs Long_Float (R.Value)
           <= Bound * Long_Float (Sum), "NPV at IRR is zero");
      elsif Name = "mirr" then
         for X of V (3 .. V'Last) loop
            if X /= 0.0 then
               if Previous /= 0.0 and then (X > 0.0) /= (Previous > 0.0) then
                  Changes := Changes + 1;
               end if;
               Previous := X;
            end if;
         end loop;
         if Changes = 1 then
            R := C.Irr (V (3 .. V'Last));
            Assert (R.Err.Kind = Ok, "IRR for MIRR property");
            Back := C.Mirr (V (3 .. V'Last), R.Value, R.Value);
            Assert (Back.Err.Kind = Ok and then abs Long_Float (Back.Value - R.Value)
              <= Bound * Scale, "MIRR at IRR returns IRR");
         end if;
      end if;
   end Cash_Property;
   procedure Row (Line : String) is
      function F (N : Positive) return String is (Fixture_Reader.Field (Line, N));
      Name : constant String := F (1);
      Args : constant String := F (4);
      V : C.Vector (1 .. 100);
      N : Positive := 1;
      Y : Real;
      E : Error;
      Expected : constant String := F (5);
      W : constant When_Kind :=
        (if F (3) = "begin" then Begin_Of_Period else End_Of_Period);
   begin
      if Name not in "annuity_pv" | "annuity_fv" | "growing_annuity_pv"
        | "perpetuity" | "growing_perpetuity" | "sinking_fund_payment"
        | "npv" | "irr" | "mirr" then return; end if;
      Rows := Rows + 1;
      Counts ((if Name = "annuity_pv" then Pv elsif Name = "annuity_fv" then Fv
        elsif Name = "growing_annuity_pv" then Growing
        elsif Name = "perpetuity" then Level_Forever
        elsif Name = "growing_perpetuity" then Growing_Forever
        elsif Name = "sinking_fund_payment" then Fund
        elsif Name = "npv" then Present elsif Name = "irr" then Internal
        else Modified)) := @ + 1;
      for Ch of Args loop
         if Ch = ',' then N := N + 1; end if;
      end loop;
      for I in 1 .. N loop V (I) := Real (Num (Part (Args, I))); end loop;
      Evaluate (Name, V (1 .. N), W, Y, E);
      if Expected'Length > 4 and then Expected (Expected'First .. Expected'First + 3) = "err:" then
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
         Annuity_Property (Name, V (1 .. N), W, Y,
           4.0 * Num (F (7)) * Long_Float (Real'Epsilon) * Num (F (6)));
         Cash_Property (Name, V (1 .. N), Y, Num (F (7)), Num (F (6)));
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
   for N of Counts loop Assert (N >= 6, "all nine groups replayed"); end loop;
   Assert (Rows >= 300 and then Errors >= 20, "fixture coverage");
end Cash_Annuity_Checks;
