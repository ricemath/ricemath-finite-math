with Ada.Text_IO;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Strings.Maps;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Finite_Math.Annuity;
with Ricemath_Finite_Math.Cash_Flows;
with Ricemath_Finite_Math.Absorbing;
with Ricemath_Finite_Math.Amortization;
procedure Finance_Checks (Path : String) is
   use Ricemath_Finite_Math;
   use AUnit.Assertions;
   package A is new Ricemath_Finite_Math.Absorbing (Real);
   package L is new Ricemath_Finite_Math.Amortization (Real);
   package An is new Ricemath_Finite_Math.Annuity (Real);
   package C is new Ricemath_Finite_Math.Cash_Flows (Real);
   use type L.Count;
   Rows : Natural := 0;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Current_Timing : When_Kind := End_Of_Period;
   function Part (S : String; N : Positive) return String
   is (if Ada.Strings.Fixed.Index (S, ",") = 0 then S else Fixture_Reader.Field
     (Ada.Strings.Fixed.Translate (S,
       Ada.Strings.Maps.To_Mapping (",", [ASCII.HT])), N));
   function Num (S : String) return Long_Float is
      Found : Boolean;
   begin
      return Fixture_Reader.Parse_Float (S, Found);
   end Num;
   --  Given boundary inputs, validation keeps Rust's order and error names.
   procedure Scalar_Checks is
      Zero : Real := 0.0;
      Nan : constant Real := Zero / Zero;
      Inf : constant Real := 1.0 / Zero;
      procedure Invalid (E : Error; Name : String) is
      begin
         Assert (E.Kind = Invalid_Input and then E.Name.Data = Name,
           "validation: " & Name & Message (E));
      end Invalid;
   begin
      for Bad of C.Vector'[-1.0, Nan, Inf] loop
         Invalid (C.Npv (Bad, [Nan]).Err, "rate");
         Invalid (C.Mirr ([-1.0, 1.0], Bad, Bad).Err, "finance_rate");
         Invalid (C.Mirr ([-1.0, 1.0], 0.0, Bad).Err, "reinvest_rate");
         Invalid (An.Annuity_Pv (Bad, -1.0, Nan, End_Of_Period).Err, "rate");
      end loop;
      for Bad of C.Vector'[Nan, Inf] loop
         Invalid (C.Npv (0.0, [Bad]).Err, "values");
         Invalid (C.Irr ([Bad, 1.0]).Err, "values");
         Invalid (C.Mirr ([Bad, 1.0], -1.0, -1.0).Err, "values");
      end loop;
      Invalid (C.Irr ([1.0]).Err, "values");
      Invalid (An.Annuity_Fv (0.0, -1.0, Nan, End_Of_Period).Err, "nper");
      Invalid (An.Sinking_Fund_Payment (0.0, 0.0, Nan, End_Of_Period).Err, "nper");
      Assert (C.Npv (Real'Last, [7.0]).Value = 7.0 and then
        C.Npv (-0.5, [Real'Last, 0.0]).Value = Real'Last, "time zero and zero flow");
      Assert (C.Npv (-0.5, [0.0, Real'Last]).Err.Kind = No_Value, "NPV overflow");
      Assert (C.Npv (0.0, [Real'Last, 1.0, -Real'Last]).Value = 1.0,
        "compensated cancellation");
   end Scalar_Checks;
   --  Given each successful scalar fixture, its Rust route P identity holds.
   procedure Scalar_Properties
     (Name : String; V : A.Vector; Y, K, Scale : Long_Float) is
      Bound : constant Long_Float := 4.0 * K * Long_Float (Real'Epsilon) * Scale;
      R, Back, Previous : Real := 0.0;
      W : When_Kind := Current_Timing;
      Flows : C.Vector (V'Range) := C.Vector (V);
      Changes : Natural := 0;
      Positive, Seen : Boolean := False;
   begin
      if Name = "annuity_fv" then
         if V (1) < 0.0 then
            W := (if W = End_Of_Period then Begin_Of_Period else End_Of_Period);
            R := An.Annuity_Pv (-V (1) / (1.0 + V (1)), V (2), V (3), W).Value;
         else
            R := An.Annuity_Pv (V (1), V (2), V (3), W).Value *
              Math.Exp (V (2) * An.Numbers.Log_One_Plus (V (1)));
         end if;
      elsif Name = "growing_annuity_pv" and then V (2) = 0.0 then
         R := An.Annuity_Pv (V (1), V (3), V (4), End_Of_Period).Value;
      elsif Name = "growing_perpetuity" then
         R := An.Growing_Perpetuity (V (1), 0.0, V (3)).Value;
         Back := An.Perpetuity (V (1), V (3), End_Of_Period).Value;
         Assert (abs Long_Float (R - Back) <= Bound, "zero perpetual growth");
         return;
      elsif Name = "perpetuity" then
         for N of C.Vector'[10.0, 100.0, 1000.0] loop
            R := An.Annuity_Pv (V (1), N, V (2), W).Value;
            Assert (abs R >= abs Previous and then abs Long_Float (R) <= abs Y + Bound,
              "perpetuity limit");
            Previous := R;
         end loop;
         return;
      elsif Name = "sinking_fund_payment" then
         Back := An.Annuity_Fv (V (1), V (2), Real (Y), W).Value;
         Assert (abs Long_Float (Back - V (3)) <= Bound * abs (Long_Float (V (3)) / Y),
           "sinking inverse");
         return;
      elsif Name = "irr" then
         R := C.Npv (Real (Y), Flows).Value;
         for I in Flows'Range loop
            Back := Back + abs Flows (I) * Math.Exp
              (-Real (I - Flows'First) * An.Numbers.Log_One_Plus (Real (Y)));
         end loop;
         Assert (abs Long_Float (R) <= 4.0 * K * Long_Float (Real'Epsilon) *
           Long_Float (Back), "IRR residual");
         return;
      elsif Name = "mirr" then
         Flows := (others => 0.0);
         Flows (3 .. V'Last) := C.Vector (V (3 .. V'Last));
         for X of Flows loop
            if X /= 0.0 then
               if Seen and then Positive /= (X > 0.0) then
                  Changes := Changes + 1;
               end if;
               Positive := X > 0.0;
               Seen := True;
            end if;
         end loop;
         if Changes = 1 then
            R := C.Irr (Flows (3 .. V'Last)).Value;
            Back := C.Mirr (Flows (3 .. V'Last), R, R).Value;
            Assert (abs Long_Float (R - Back) <= Bound, "MIRR at IRR");
         end if;
         return;
      else
         return;
      end if;
      Assert (abs (Long_Float (R) - Y) <= Bound, Name & " property");
   end Scalar_Properties;
   procedure Properties (Name : String; V, Y : A.Vector; K, Scale : Long_Float) is
      Tol : constant Long_Float := 4.0 * K * Long_Float (Real'Epsilon);
      S : L.Schedule_State;
      P : L.Period;
      E : Error;
      Has : Boolean;
      Sum : Real := 0.0;
      N : constant Natural := Natural (V (if Name in "schedule" | "balance_after"
        | "total_interest" | "total_paid" then 2 else 1));
      R : L.Scalar_Result;
   begin
      if Name = "schedule" then
         L.Schedule (V (1), L.Count (N), V (3), S, E);
         for I in 1 .. N loop
            Assert (L.Remaining (S) = L.Count (N - I + 1), "size hint");
            L.Next_Period (S, P, Has);
            Assert (Has and then P.Number = L.Count (I), "number");
            Assert (abs Long_Float (P.Interest + P.Principal - P.Payment)
              <= Tol * Scale, "payment parts");
            Sum := Sum + P.Principal;
         end loop;
         Assert (P.Balance = 0.0 and then L.Remaining (S) = 0, "closes");
         Assert (abs Long_Float (Sum - V (3)) <= Tol * Long_Float (N) * Scale,
           "principal sum");
         for I in 1 .. 2 loop
            L.Next_Period (S, P, Has);
            Assert (not Has, "exhausted");
         end loop;
      elsif Name = "balance_after" then
         L.Schedule (V (1), L.Count (N), V (3), S, E);
         P.Balance := V (3);
         for I in 1 .. Natural (V (4)) loop
            L.Next_Period (S, P, Has);
         end loop;
         Assert (P.Balance = Y (1), "balance agrees with schedule");
      elsif Name in "total_interest" | "total_paid" then
         R := L.Total_Paid (V (1), L.Count (N), V (3));
         if Name = "total_interest" then
            Assert (abs Long_Float (Y (1) + V (3) - R.Value) <= Tol * Scale, "totals");
         else
            L.Schedule (V (1), L.Count (N), V (3), S, E);
            L.Next_Period (S, P, Has);
            Assert (abs Long_Float (Y (1) - Real (N) * P.Payment) <= Tol * Scale, "paid");
         end if;
      elsif Name = "expected_steps" then
         for X of Y loop
            Assert (X >= 1.0, "steps at least one");
         end loop;
      elsif Name = "fundamental_matrix" then
         for I in 0 .. N - 1 loop
            for J in 0 .. N - 1 loop
               Sum := 0.0;
               for H in 0 .. N - 1 loop
                  Sum := Sum + ((if I = H then 1.0 else 0.0) - V (2 + I * N + H))
                    * Y (1 + H * N + J);
               end loop;
               Assert (abs Long_Float (Sum - (if I = J then 1.0 else 0.0))
                 <= Tol * Scale, "fundamental residual");
            end loop;
         end loop;
      else
         for I in 0 .. N - 1 loop
            Sum := 0.0;
            for J in 1 .. Natural (V (2)) loop
               Sum := Sum + Y (I * Natural (V (2)) + J);
            end loop;
            Assert (abs Long_Float (Sum - 1.0) <= Tol * Long_Float (N), "probability sum");
         end loop;
      end if;
   end Properties;
   procedure Evaluate (Name : String; V : A.Vector; Y : in out A.Vector;
     Len : out Natural; E : out Error) is
      S : L.Schedule_State;
      P : L.Period;
      Has : Boolean;
      Work : A.Vector (1 .. 300) := (others => 0.0);
      N, B, Qlen : Natural;
      R : L.Scalar_Result;
      Ar : An.Scalar_Result;
      Cr : C.Scalar_Result;
   begin
      Len := 1;
      if Name in "annuity_pv" | "annuity_fv" | "growing_annuity_pv"
        | "perpetuity" | "growing_perpetuity" | "sinking_fund_payment" then
         Ar := (if Name = "annuity_pv" then An.Annuity_Pv (V (1), V (2), V (3), Current_Timing)
           elsif Name = "annuity_fv" then An.Annuity_Fv (V (1), V (2), V (3), Current_Timing)
           elsif Name = "growing_annuity_pv" then An.Growing_Annuity_Pv (V (1), V (2), V (3), V (4))
           elsif Name = "perpetuity" then An.Perpetuity (V (1), V (2), Current_Timing)
           elsif Name = "growing_perpetuity" then An.Growing_Perpetuity (V (1), V (2), V (3))
           else An.Sinking_Fund_Payment (V (1), V (2), V (3), Current_Timing));
         Y (1) := Ar.Value;
         E := Ar.Err;
      elsif Name in "npv" | "irr" | "mirr" then
         Cr := (if Name = "npv" then C.Npv (V (1), C.Vector (V (2 .. V'Last)))
           elsif Name = "irr" then C.Irr (C.Vector (V))
           else C.Mirr (C.Vector (V (3 .. V'Last)), V (1), V (2)));
         Y (1) := Cr.Value;
         E := Cr.Err;
      elsif Name in "schedule" | "balance_after" | "total_interest" | "total_paid" then
         N := Natural (V (2));
         if Name = "schedule" then
            L.Schedule (V (1), L.Count (N), V (3), S, E);
            if E.Kind = Ok then
               for I in 1 .. Natural (V (4)) loop
                  L.Next_Period (S, P, Has);
                  Assert (Has and then P.Number = L.Count (I), "schedule count");
               end loop;
               Y (1 .. 4) := (P.Payment, P.Interest, P.Principal, P.Balance);
            end if;
            Len := 4;
         else
            R := (if Name = "balance_after" then
              L.Balance_After (V (1), L.Count (N), V (3), L.Count (V (4)))
              elsif Name = "total_interest" then
              L.Total_Interest (V (1), L.Count (N), V (3))
              else L.Total_Paid (V (1), L.Count (N), V (3)));
            E := R.Err;
            Y (1) := R.Value;
         end if;
      else
         N := Natural (V (1));
         Qlen := N * N;
         if Name = "fundamental_matrix" then
            Len := Qlen;
            A.Fundamental_Matrix (N, V (2 .. V'Last), Y (1 .. Len),
              Work (1 .. 2 * Qlen), E);
         elsif Name = "expected_steps" then
            Len := N;
            A.Expected_Steps (N, V (2 .. V'Last), Y (1 .. Len),
              Work (1 .. 2 * Qlen + N), E);
         else
            B := Natural (V (2));
            Len := N * B;
            Qlen := Natural'Min (Qlen, V'Length - 2);
            A.Absorption_Probabilities (N, B, V (3 .. 2 + Qlen),
              V (3 + Qlen .. V'Last), Y (1 .. Len),
              Work (1 .. 3 * N * N), E);
         end if;
      end if;
   end Evaluate;
   procedure Row (Line : String) is
      function F (N : Positive) return String
      is (Fixture_Reader.Field (Line, N));
      Name : constant String := F (1);
      Args : constant String := F (4);
      E : Error;
      Y : A.Vector (1 .. 100) := (others => 0.0);
      Len : Natural := 1;
      V : A.Vector (1 .. 100);
      Count : Positive := 1;
   begin
      if Name not in "fundamental_matrix" | "expected_steps"
        | "absorption_probabilities" | "schedule" | "balance_after"
        | "total_interest" | "total_paid" | "annuity_pv" | "annuity_fv"
        | "growing_annuity_pv" | "perpetuity" | "growing_perpetuity"
        | "sinking_fund_payment" | "npv" | "irr" | "mirr"
      then
         return;
      end if;
      Current_Timing := (if F (3) = "begin" then Begin_Of_Period else End_Of_Period);
      Rows := Rows + 1;
      for C of Args loop
         if C = ',' then
            Count := Count + 1;
         end if;
      end loop;
      for I in 1 .. Count loop
         V (I) := Real (Num (Part (Args, I)));
      end loop;
      Evaluate (Name, V (1 .. Count), Y, Len, E);
      if F (5)'Length >= 4 and then F (5) (F (5)'First .. F (5)'First + 3) = "err:" then
         declare
            Expected : constant String := F (5);
            Kind : constant String := (case E.Kind is
              when Invalid_Input => "InvalidInput:" & E.Name.Data,
              when Length_Mismatch => "LengthMismatch:" & E.Slice.Data,
              when Singular => "Singular", when No_Value => "NoValue",
              when No_Solution => "NoSolution",
              when others => "unexpected");
         begin
            Assert (Expected = "err:" & Kind, Name & F (2) & Message (E));
         end;
      else
         Assert (E.Kind = Ok, Name & F (2) & Message (E));
         if Name in "fundamental_matrix" | "expected_steps" | "absorption_probabilities"
           | "schedule" | "balance_after" | "total_interest" | "total_paid" then
            Properties (Name, V (1 .. Count), Y (1 .. Len), Num (F (7)), Num (Part (F (6), 1)));
         end if;
         Scalar_Properties (Name, V (1 .. Count), Long_Float (Y (1)),
           Num (F (7)), Num (Part (F (6), 1)));
         for I in 1 .. Len loop
            Assert (Fixture_Reader.Within (Long_Float (Y (I)), Num (Part (F (5), I)),
              Num (F (7)), Long_Float (Real'Epsilon), Num (Part (F (6), I))),
              Name & F (2) & " element" & I'Image);
            if F (9) /= "-" then
               Assert (Fixture_Reader.Within (Long_Float (Y (I)), Num (Part (F (9), I)),
                 Num (F (7)), Long_Float (Real'Epsilon), Num (Part (F (6), I)),
                 abs (Num (Part (F (9), I)) - Num (Part (F (5), I)))), "route X");
            end if;
         end loop;
      end if;
   end Row;
   procedure Edges is
      E : Error;
      X : A.Vector (1 .. 1) := [others => 0.0];
      W : A.Vector (1 .. 3) := [others => 0.0];
      Z : A.Vector (1 .. 0);
      R : L.Scalar_Result;
      S : L.Schedule_State;
      Nan : constant Real := Real (Num ("nan"));
      Sizes : constant array (1 .. 3) of Natural := [0, Natural'Last, Natural'Last / 2];
   begin
      for T of Sizes loop
         A.Fundamental_Matrix (T, Z, Z, Z, E);
         Assert (E.Kind = Invalid_Input and then E.Name.Data = "t", "size");
         A.Expected_Steps (T, Z, Z, Z, E);
         Assert (E.Kind = Invalid_Input and then E.Name.Data = "t", "size");
         A.Absorption_Probabilities (T, 1, Z, Z, Z, Z, E);
         Assert (E.Kind = Invalid_Input and then E.Name.Data = "t", "size");
      end loop;
      A.Absorption_Probabilities (1, 0, Z, Z, Z, Z, E);
      Assert (E.Kind = Invalid_Input and then E.Name.Data = "a", "a zero");
      A.Absorption_Probabilities (2, Natural'Last, Z, Z, Z, Z, E);
      Assert (E.Kind = Invalid_Input and then E.Name.Data = "a", "a size");
      A.Fundamental_Matrix (1, [Nan], X, W (1 .. 1), E);
      Assert (E.Kind = Length_Mismatch and then E.Slice.Data = "work", "order");
      A.Fundamental_Matrix (1, [Nan], X, W (1 .. 2), E);
      Assert (E.Kind = Invalid_Input and then E.Name.Data = "q", "NaN q");
      X := [others => Nan];
      W := [others => Nan];
      A.Fundamental_Matrix (1, [0.0], X, W (1 .. 2), E);
      Assert (E.Kind = Ok and then X (1) = 1.0, "ignored buffers");
      A.Absorption_Probabilities (1, 1, [0.5], [Real'Last], X, W, E);
      Assert (E.Kind = No_Value, "probability overflow");
      declare
         Q : constant A.Vector := [0.0, 0.0, 0.0, 1.0 - Real'Epsilon];
         O : A.Vector (1 .. 4);
         Work : A.Vector (1 .. 12);
      begin
         A.Fundamental_Matrix (2, Q, O, Work (1 .. 8), E);
         Assert (E.Kind = Singular, "near singular inverse");
         A.Expected_Steps (2, Q, O (1 .. 2), Work (1 .. 10), E);
         Assert (E.Kind = Singular, "near singular solve");
         A.Absorption_Probabilities (2, 1, Q, [1.0, 1.0], O (1 .. 2), Work, E);
         Assert (E.Kind = Singular, "near singular probabilities");
      end;
      R := L.Balance_After (0.0, L.Count'Last, 100.0, L.Count'Last);
      Assert (R.Err.Kind = Ok and then R.Value = 0.0, "full u32 count");
      R := L.Balance_After (-1.0, 0, Nan, 1);
      Assert (R.Err.Kind = Invalid_Input and then R.Err.Name.Data = "rate", "loan order");
      L.Schedule (2.0, 1, Real'Last, S, E);
      Assert (E.Kind = No_Value, "loan overflow");
   end Edges;
   File : Ada.Text_IO.File_Type;
begin
   Edges;
   Scalar_Checks;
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
   Assert (Rows > 400, "all target fixture groups are present");
end Finance_Checks;
