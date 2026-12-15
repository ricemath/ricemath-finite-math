with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Finite_Math.Absorbing;
with Ricemath_Finite_Math.Amortization;
procedure Finance_Checks (Path : String) is
   use Ricemath_Finite_Math;
   use AUnit.Assertions;
   package A is new Ricemath_Finite_Math.Absorbing (Real);
   package L is new Ricemath_Finite_Math.Amortization (Real);
   use type L.Count;
   Rows : Natural := 0;
   function Part (S : String; N : Positive) return String is
      First : Positive := S'First;
      Count : Positive := 1;
   begin
      for I in S'Range loop
         if S (I) = ',' then
            if Count = N then
               return S (First .. I - 1);
            end if;
            First := I + 1;
            Count := Count + 1;
         end if;
      end loop;
      return S (First .. S'Last);
   end Part;
   function Num (S : String) return Long_Float is
      Found : Boolean;
   begin
      return Fixture_Reader.Parse_Float (S, Found);
   end Num;
   procedure Properties (Name, Args : String; Y : A.Vector; K, Scale : Long_Float) is
      function V (I : Positive) return Real is (Real (Num (Part (Args, I))));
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
   procedure Evaluate (Name, Args : String; Y : in out A.Vector;
     Len : out Natural; E : out Error) is
      Count : Positive := 1;
      S : L.Schedule_State;
      P : L.Period;
      Has : Boolean;
   begin
      Len := 1;
      for C of Args loop
         if C = ',' then
            Count := Count + 1;
         end if;
      end loop;
      declare
         V : A.Vector (1 .. Count);
         Work : A.Vector (1 .. 300) := (others => 0.0);
         N, B, Offset, Qlen : Natural;
         R : L.Scalar_Result;
      begin
         for I in V'Range loop
            V (I) := Real (Num (Part (Args, I)));
         end loop;
         if Name in "schedule" | "balance_after" | "total_interest" | "total_paid" then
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
               if Name = "balance_after" then
                  R := L.Balance_After (V (1), L.Count (N), V (3), L.Count (V (4)));
               elsif Name = "total_interest" then
                  R := L.Total_Interest (V (1), L.Count (N), V (3));
               else
                  R := L.Total_Paid (V (1), L.Count (N), V (3));
               end if;
               E := R.Err;
               Y (1) := R.Value;
            end if;
         else
            N := Natural (V (1));
            Qlen := N * N;
            Offset := (if Name = "absorption_probabilities" then 2 else 1);
            if Name = "fundamental_matrix" then
               Len := Qlen;
               A.Fundamental_Matrix (N, V (2 .. Count), Y (1 .. Len), Work (1 .. 2 * Qlen), E);
            elsif Name = "expected_steps" then
               Len := N;
               A.Expected_Steps (N, V (2 .. Count), Y (1 .. Len), Work (1 .. 2 * Qlen + N), E);
            else
               B := Natural (V (2));
               Len := N * B;
               Qlen := Natural'Min (Qlen, Count - Offset);
               A.Absorption_Probabilities (N, B, V (3 .. 2 + Qlen),
                 V (3 + Qlen .. Count), Y (1 .. Len), Work (1 .. 3 * N * N), E);
            end if;
         end if;
      end;
   end Evaluate;
   procedure Row (Line : String) is
      function F (N : Positive) return String
      is (Fixture_Reader.Field (Line, N));
      Name : constant String := F (1);
      Args : constant String := F (4);
      E : Error;
      Y : A.Vector (1 .. 100) := (others => 0.0);
      Len : Natural := 1;
   begin
      if Name not in "fundamental_matrix" | "expected_steps"
        | "absorption_probabilities" | "schedule" | "balance_after"
        | "total_interest" | "total_paid"
      then
         return;
      end if;
      Rows := Rows + 1;
      Evaluate (Name, Args, Y, Len, E);
      if F (5)'Length >= 4 and then F (5) (F (5)'First .. F (5)'First + 3) = "err:" then
         declare
            Expected : constant String := F (5);
            Kind : constant String := (case E.Kind is
              when Invalid_Input => "InvalidInput:" & E.Name.Data,
              when Length_Mismatch => "LengthMismatch:" & E.Slice.Data,
              when Singular => "Singular", when No_Value => "NoValue",
              when others => "unexpected");
         begin
            Assert (Expected = "err:" & Kind, Name & F (2) & Message (E));
         end;
      else
         Assert (E.Kind = Ok, Name & F (2) & Message (E));
         Properties (Name, Args, Y (1 .. Len), Num (F (7)), Num (Part (F (6), 1)));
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
      P : L.Period;
      Has : Boolean;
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
      L.Schedule (0.0, 1, -100.0, S, E);
      L.Next_Period (S, P, Has);
      Assert (E.Kind = Ok and then Has and then P.Balance = 0.0, "negative loan");
   end Edges;
   File : Ada.Text_IO.File_Type;
begin
   Edges;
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
   Assert (Rows > 150, "all target fixture groups are present");
end Finance_Checks;
