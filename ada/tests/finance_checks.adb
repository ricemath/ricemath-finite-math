with Ricemath_Finite_Math.Depreciation;
with Ricemath_Finite_Math.Interest;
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
   package D is new Ricemath_Finite_Math.Depreciation (Real);
   package I is new Ricemath_Finite_Math.Interest (Real);
   use type D.Count;
   Target_Rows, Target_Errors : Natural := 0;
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
   --  Given level and signed flows, when valued in either precision, then
   --  inverse, limit, root and validation properties hold (Rust test ports).
   procedure Scalar_Checks is
      R, Previous : Real := 0.0;
      Bound : constant Real := 128.0 * Real'Model_Epsilon;
      type Counts is array (Positive range <>) of Integer;
   begin
      for W in When_Kind loop
         R := An.Annuity_Pv (0.1, 10.0, 1.0, W).Value;
         Assert (abs (An.Annuity_Fv (0.1, 10.0, 1.0, W).Value - R * Math.Exp (10.0 * An.Numbers.Log_One_Plus (0.1))) <= Bound * R * 4.0, "FV from PV");
         R := An.Sinking_Fund_Payment (0.1, 10.0, 1.0, W).Value;
         Assert (abs (An.Annuity_Fv (0.1, 10.0, R, W).Value - 1.0) <= Bound, "sinking inverse");
         Previous := 0.0;
         for N of Counts'[10, 100, 1000] loop
            R := An.Annuity_Pv (0.1, Real (N), 1.0, W).Value;
            Assert (R >= Previous and then R <= An.Perpetuity (0.1, 1.0, W).Value + Bound, "perpetuity limit");
            Previous := R;
         end loop;
         Assert (An.Annuity_Pv (-0.5, 2048.0, 1.0, W).Err.Kind = No_Value and then An.Annuity_Fv (-0.5, 2048.0, 1.0, W).Value = 2.0 - Real (When_Kind'Pos (W)), "finite FV despite overflowing PV");
      end loop;
      Assert (abs (An.Growing_Annuity_Pv (0.1, 0.0, 10.0, 1.0).Value - An.Annuity_Pv (0.1, 10.0, 1.0, End_Of_Period).Value) <= Bound, "zero annuity growth");
      Assert (An.Growing_Perpetuity (0.1, 0.0, 1.0).Value = An.Perpetuity (0.1, 1.0, End_Of_Period).Value, "zero perpetual growth");
      for Bad of C.Vector'[-1.0, Real (Num ("NaN")), Real (Num ("inf"))] loop
         Assert (C.Npv (Bad, [1.0]).Err = Invalid_Input_Error ("rate", "must be finite and greater than -1"), "NPV rate");
         Assert (C.Mirr ([-1.0, 1.0], Bad, 0.0).Err = Invalid_Input_Error ("finance_rate", "must be finite and greater than -1"), "finance rate");
         Assert (C.Mirr ([-1.0, 1.0], 0.0, Bad).Err = Invalid_Input_Error ("reinvest_rate", "must be finite and greater than -1"), "reinvest rate");
      end loop;
      Assert (C.Npv (0.0, [Real'Last, 1.0, -Real'Last]).Value = 1.0, "compensated cancellation");
      Assert (C.Mirr ([Real (Num ("NaN")), 1.0], -1.0, -1.0).Err = Invalid_Input_Error ("values", "must hold only finite values"), "values precede rates");
      R := C.Irr ([-100.0, 50.0, 75.0]).Value;
      Assert (abs C.Npv (R, [-100.0, 50.0, 75.0]).Value <= Bound * 225.0, "IRR residual");
      Assert (abs (C.Mirr ([-100.0, 50.0, 75.0], R, R).Value - R) <= Bound, "MIRR at IRR");
      Assert (C.Npv (Real'Last, [7.0]).Value = 7.0 and then C.Npv (-0.5, [Real'Last, 0.0]).Value = Real'Last, "time zero and zero flow");
      Assert (C.Npv (-0.5, [0.0, Real'Last]).Err.Kind = No_Value, "NPV overflow");
      Assert (C.Irr ([0.0, 0.0]).Err.Kind = No_Solution and then C.Mirr ([0.0, 0.0], 0.0, 0.0).Err.Kind = No_Solution, "missing signs");
   end Scalar_Checks;
   procedure Properties (Name : String; V, Y : A.Vector; K, Scale : Long_Float) is
      Tol : constant Long_Float := 4.0 * K * Long_Float (Real'Model_Epsilon);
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
   --  Given boundary inputs, when called in either type, then Rust errors and caps hold.
   procedure Target_Edges is
      Nan : constant Real := Real (Num ("NaN"));
      Inf : constant Real := Real (Num ("inf"));
      procedure Bad (R : I.Scalar_Result; Name : String) is
      begin
         Assert (R.Err.Kind = Invalid_Input and then R.Err.Name.Data = Name, "invalid " & Name);
      end Bad;
   begin
      Bad (I.Simple_Interest (Nan, 0.0, 1.0), "principal"); Bad (I.Simple_Interest (1.0, Inf, 1.0), "rate"); Bad (I.Simple_Interest (1.0, 0.0, -1.0), "time");
      Bad (I.Compound_Amount (1.0, Inf, 1, 1.0), "annual_rate"); Bad (I.Compound_Amount (1.0, -1.0, 1, 1.0), "annual_rate"); Bad (I.Compound_Amount (1.0, 0.0, 0, 1.0), "periods_per_year"); Bad (I.Compound_Amount (1.0, 0.0, 1, -1.0), "years");
      Bad (I.Continuous_Amount (Nan, 0.0, 1.0), "principal"); Bad (I.Continuous_Amount (1.0, Inf, 1.0), "annual_rate"); Bad (I.Continuous_Amount (1.0, 0.0, -1.0), "years");
      Bad (I.Effective_Rate (Inf, 1), "nominal_rate"); Bad (I.Effective_Rate (-1.0, 1), "nominal_rate"); Bad (I.Effective_Rate (0.0, 0), "periods_per_year");
      Bad (I.Nominal_Rate (Nan, 1), "effective_rate"); Bad (I.Nominal_Rate (-1.0, 1), "effective_rate"); Bad (I.Nominal_Rate (0.0, 0), "periods_per_year");
      Bad (I.Time_To_Multiple (Inf, 1.0), "rate"); Bad (I.Time_To_Multiple (-1.0, 1.0), "rate"); Bad (I.Time_To_Multiple (1.0, 0.0), "multiple"); Bad (I.Time_To_Multiple (1.0, Nan), "multiple");
      Assert (I.Time_To_Multiple (0.0, 1.0).Err.Kind = No_Value and then I.Compound_Amount (1.0, 0.0, I.Count'Last, 0.0).Value = 1.0, "zero rate and full count");
      Assert (I.Simple_Interest (1.0, -2.0, 1.0).Value = -2.0 and then I.Continuous_Amount (1.0, -2.0, 0.0).Value = 1.0, "negative rates");
      Assert (D.Straight_Line (Real'Last, 0.0, 1).Value = Real'Last and then D.Double_Declining_Balance (Real'Last, 0.0, 1, 1).Value = Real'Last and then D.Sum_Of_Years_Digits (Real'Last, 0.0, 1, 1).Value = Real'Last, "finite extreme expenses");
      Assert (D.Sum_Of_Years_Digits (Real'Last, 0.0, D.Count'Last, D.Count'Last).Err.Kind = Ok and then D.Declining_Balance (Real'Last, 1.0e-30, 2, 2).Value > 0.0, "large life and underflowed ratio");
      for Cost of A.Vector'[Nan, Inf, 0.0] loop
         Assert (D.Straight_Line (Cost, 0.0, 1).Err.Kind = Invalid_Input and then D.Declining_Balance (Cost, 0.0, 1, 1).Err.Kind = Invalid_Input and then D.Double_Declining_Balance (Cost, 0.0, 1, 1).Err.Kind = Invalid_Input and then D.Sum_Of_Years_Digits (Cost, 0.0, 1, 1).Err.Kind = Invalid_Input, "invalid costs");
      end loop;
   end Target_Edges;
   procedure Target_Evaluate (Name : String; V : A.Vector; Y : in out A.Vector; E : out Error) is
      Dr : D.Scalar_Result;
      Ir : I.Scalar_Result;
   begin
      if Name in "straight_line" | "declining_balance" | "double_declining_balance" | "sum_of_years_digits" then
         Dr := (if Name = "straight_line" then D.Straight_Line (V (1), V (2), D.Count (V (3)))
           elsif Name = "declining_balance" then D.Declining_Balance (V (1), V (2), D.Count (V (3)), D.Count (V (4)))
           elsif Name = "double_declining_balance" then D.Double_Declining_Balance (V (1), V (2), D.Count (V (3)), D.Count (V (4)))
           else D.Sum_Of_Years_Digits (V (1), V (2), D.Count (V (3)), D.Count (V (4))));
         Y (1) := Dr.Value;
         E := Dr.Err;
      elsif Name in "simple_interest" | "compound_amount" | "continuous_amount" | "effective_rate" | "nominal_rate" | "time_to_multiple" then
         Ir := (if Name = "simple_interest" then I.Simple_Interest (V (1), V (2), V (3))
           elsif Name = "compound_amount" then I.Compound_Amount (V (1), V (2), I.Count (V (3)), V (4))
           elsif Name = "continuous_amount" then I.Continuous_Amount (V (1), V (2), V (3))
           elsif Name = "effective_rate" then I.Effective_Rate (V (1), I.Count (V (2)))
           elsif Name = "nominal_rate" then I.Nominal_Rate (V (1), I.Count (V (2)))
           else I.Time_To_Multiple (V (1), V (2)));
         Y (1) := Ir.Value;
         E := Ir.Err;
      end if;
   end Target_Evaluate;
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
      if Name in "straight_line" | "declining_balance" | "double_declining_balance"
        | "sum_of_years_digits" | "simple_interest" | "compound_amount"
        | "continuous_amount" | "effective_rate" | "nominal_rate" | "time_to_multiple" then
         Target_Evaluate (Name, V, Y, E);
      elsif Name in "annuity_pv" | "annuity_fv" | "growing_annuity_pv"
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
   --  Given valid fixture inputs, when evaluated, then Rust route P holds.
   procedure Target_Properties (Name : String; V : A.Vector; Y : Real;
     K, Scale : Long_Float; P_Tol : String) is
      Bound : constant Long_Float := K * Long_Float (Real'Model_Epsilon) * Scale;
      Got, Want : Real := Y;
      Tol : Long_Float := 4.0 * Bound;
      Sum : Long_Float := 0.0;
      R : D.Scalar_Result;
      N : D.Count;
   begin
      if Name = "straight_line" then
         Got := V (3) * Y;
         Want := V (1) - V (2);
      elsif Name in "declining_balance" | "double_declining_balance" | "sum_of_years_digits" then
         N := D.Count (V (3));
         Tol := 4.0 * K * Long_Float (Real'Model_Epsilon) * Long_Float (N) * Long_Float (V (1));
         for P in 1 .. N loop
            R := (if Name = "declining_balance" then D.Declining_Balance (V (1), V (2), N, P)
              elsif Name = "double_declining_balance" then D.Double_Declining_Balance (V (1), V (2), N, P)
              else D.Sum_Of_Years_Digits (V (1), V (2), N, P));
            Assert (R.Err.Kind = Ok and then R.Value >= 0.0, "nonnegative expense");
            Sum := Sum + Long_Float (R.Value);
            if Name = "double_declining_balance" then
               Assert (Long_Float (V (1)) - Sum >= Long_Float (V (2)) - Tol, "salvage cap");
            end if;
         end loop;
         Sum := Sum - (Long_Float (V (1)) - Long_Float (V (2)));
         Assert ((if Name = "double_declining_balance" then Sum <= Tol else abs Sum <= Tol), Name & " depreciable sum " & Sum'Image & " tolerance " & Tol'Image);
      elsif Name = "simple_interest" then
         Got := I.Simple_Interest (V (1), V (2), V (3) + V (3)).Value;
         Want := Y + Y;
      elsif Name = "compound_amount" and then V (3) = 1.0 then
         Got := V (1) * Math.Exp (V (4) * I.Numbers.Log_One_Plus (V (2)));
         Tol := Bound;
      elsif Name = "continuous_amount" and then V (2) >= 0.0 then
         Got := I.Compound_Amount (V (1), V (2), 8760, V (3)).Value;
         Tol := Long_Float (abs (V (2) * V (2) * V (3))) / (2.0 * 8760.0) * Long_Float (abs Y) + Bound;
      elsif Name = "effective_rate" and then Y /= -1.0 then
         Got := I.Nominal_Rate (Y, I.Count (V (2))).Value;
         Want := V (1);
         if P_Tol /= "-" then Tol := Num (P_Tol); end if;
      elsif Name = "nominal_rate" then
         Got := I.Effective_Rate (Y, I.Count (V (2))).Value;
         Want := V (1);
      elsif Name = "time_to_multiple" then
         Got := Math.Exp (Y * I.Numbers.Log_One_Plus (V (1)));
         Want := V (2);
         Tol := 4.0 * K * Long_Float (Real'Model_Epsilon) * Long_Float (V (2)) * (1.0 + Long_Float (abs (Y * I.Numbers.Log_One_Plus (V (1)))));
      end if;
      Assert (abs Long_Float (Got - Want) <= Tol, Name & " property");
   end Target_Properties;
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
        | "straight_line" | "declining_balance" | "double_declining_balance"
        | "sum_of_years_digits" | "simple_interest" | "compound_amount"
        | "continuous_amount" | "effective_rate" | "nominal_rate" | "time_to_multiple"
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
      if Name in "straight_line" | "declining_balance" | "double_declining_balance"
        | "sum_of_years_digits" | "simple_interest" | "compound_amount"
        | "continuous_amount" | "effective_rate" | "nominal_rate" | "time_to_multiple" then
         Target_Rows := Target_Rows + 1;
         if E.Kind /= Ok then
            Target_Errors := Target_Errors + 1;
         else
            Target_Properties (Name, V (1 .. Count), Y (1), Num (F (7)), Num (F (6)), F (8));
         end if;
      end if;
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
         for I in 1 .. Len loop
            Assert (Fixture_Reader.Within (Long_Float (Y (I)), Num (Part (F (5), I)),
              Num (F (7)), Long_Float (Real'Model_Epsilon), Num (Part (F (6), I))),
              Name & F (2) & " element" & I'Image);
            if F (9) /= "-" then
               Assert (Fixture_Reader.Within (Long_Float (Y (I)), Num (Part (F (9), I)),
                 Num (F (7)), Long_Float (Real'Model_Epsilon), Num (Part (F (6), I)),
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
         Q : constant A.Vector := [0.0, 0.0, 0.0, 1.0 - Real'Model_Epsilon];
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
   Target_Edges;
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
   Assert (Target_Rows = 350 and then Target_Errors >= 32, "all depreciation and interest rows");
   Assert (Rows > 400, "all target fixture groups are present");
end Finance_Checks;
