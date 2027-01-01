with Ada.Text_IO;
with Ada.Characters.Handling;
with Interfaces;
with AUnit.Assertions;     use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Finite_Math; use Ricemath_Finite_Math;
with Ricemath_Finite_Math.Whole_Task;
with Ricemath_Finite_Math.C_Status;

procedure Whole_Task_Checks is
   package W is new Ricemath_Finite_Math.Whole_Task (Long_Float);
   use type W.Count;
   use type W.Cheaper;
   File : Ada.Text_IO.File_Type;
   Rows : Natural := 0;

   procedure Close
     (Got, Want : Long_Float; Label_Text : String; K : Long_Float := 65536.0)
   is
   begin
      Assert
        (abs (Got - Want)
         <= K * Long_Float'Model_Epsilon * Long_Float'Max (abs Want, 1.0),
         Label_Text
         & " got="
         & Long_Float'Image (Got)
         & " want="
         & Long_Float'Image (Want));
   end Close;

   --  Given boundary inputs, when checked, then errors name the field and
   --  calendar and zero-rate cases keep the specified behavior.
   procedure Status_Checks is
      package C renames Ricemath_Finite_Math.C_Status;
      use type Interfaces.Integer_32;
   begin
      for Kind in Error_Kind loop
         declare
            Code : constant Interfaces.Integer_32 :=
              Interfaces.Integer_32 (Error_Kind'Pos (Kind));
            Name : constant String :=
              Ada.Characters.Handling.To_Lower (Error_Kind'Image (Kind));
         begin
            Assert (C.Status_Name (Code) = Name, "native status name");
            Assert
              (C.Error_Kind_Name (Code + 256 * 17) = Name,
               "encoded argument status");
         end;
      end loop;
      Assert (C.Status_Name (6) = "null_pointer", "null status");
      Assert (C.Status_Name (7) = "panic", "panic status");
      Assert (C.Status_Name (8) = "unknown_error", "unknown error status");
      Assert (C.Status_Name (-1) = "unknown", "negative status");
      Assert (C.Error_Kind_Name (-1) = "unknown", "negative code");
      Assert (C.Error_Kind_Name (-256) = "ok", "negative code low byte");
   end Status_Checks;

   procedure Float_Checks is
      package F is new Ricemath_Finite_Math.Whole_Task (Float);
      use type F.Count;
      use type F.Cheaper;
      S : constant F.Summary_Result :=
        F.Loan_Summary (1200.0, 0.0, 12, 12, (2027, 1, 1));
      G : constant F.Goal_Result := F.Savings_Goal (10000.0, 0.0, 0.0, 12, 40);
      X : constant F.Extra_Result :=
        F.Extra_Payment_Effect (1200.0, 0.0, 12, 12, 100.0);
      T : constant F.Loan_Terms := (1200.0, 0.0, 12, 12, 0.0);
      C : constant F.Comparison_Result := F.Loan_Compare (T, T);
   begin
      Assert (S.Err.Kind = Ok and then S.Payment = 100.0, "Float summary");
      Assert (G.Err.Kind = Ok and then G.Deposit = 250.0, "Float goal");
      Assert (X.Err.Kind = Ok and then X.Payments_Saved = 6, "Float extra");
      Assert
        (C.Err.Kind = Ok and then C.Cheaper_Loan = F.Equal,
         "Float comparison");
   end Float_Checks;

   procedure Edges is
      R : W.Summary_Result;
      X : W.Extra_Result;
   begin
      R := W.Loan_Summary (1200.0, 0.0, 12, 2, (2028, 1, 31));
      Assert
        (R.Err.Kind = Ok
         and then R.Last_Payment.Year = 2028
         and then R.Last_Payment.Month = 2
         and then R.Last_Payment.Day = 29,
         "leap month clipping");
      R := W.Loan_Summary (1200.0, 0.0, 12, 3, (2028, 1, 31));
      Assert
        (R.Last_Payment.Month = 3 and then R.Last_Payment.Day = 31,
         "dates stay anchored at first payment");
      R := W.Loan_Summary (1200.0, 0.0, 26, 2, (2027, 12, 25));
      Assert
        (R.Last_Payment.Year = 2028
         and then R.Last_Payment.Month = 1
         and then R.Last_Payment.Day = 8,
         "fortnight year boundary");
      R := W.Loan_Summary (1200.0, 0.0, 52, 2, (2028, 2, 24));
      Assert
        (R.Last_Payment.Month = 3 and then R.Last_Payment.Day = 2,
         "weekly leap boundary");
      R := W.Loan_Summary (1200.0, 0.0, 12, 2, (9999, 12, 31));
      Assert (R.Err.Kind = Invalid_Input, "date overflow");
      R := W.Loan_Summary (1200.0, 0.0, 12, 2, (2027, 2, 29));
      Assert (R.Err.Kind = Invalid_Input, "invalid first date");
      R := W.Loan_Summary (-1.0, 0.0, 12, 12, (2027, 1, 1));
      Assert
        (R.Err.Kind = Invalid_Input and then R.Err.Name.Data = "principal",
         "negative principal");
      R := W.Loan_Summary (1200.0, 0.0, 5, 12, (2027, 1, 1));
      Assert
        (R.Err.Kind = Invalid_Input
         and then R.Err.Name.Data = "payments_per_year",
         "bad frequency");
      R := W.Loan_Summary (1200.0, 0.0, 12, 0, (2027, 1, 1));
      Assert
        (R.Err.Kind = Invalid_Input and then R.Err.Name.Data = "payments",
         "zero payments");
      R := W.Loan_Summary (1200.0, 1001.0, 12, 12, (2027, 1, 1));
      Assert (R.Err.Kind = Invalid_Input, "percent upper bound");
      X := W.Extra_Payment_Effect (1200.0, 0.0, 12, 12, 0.0);
      Assert
        (X.Err.Kind = Ok
         and then X.Payments_After = 12
         and then X.Interest_Saved = 0.0,
         "zero extra");
      X := W.Extra_Payment_Effect (1200.0, 0.0, 12, 12, 1200.0);
      Assert
        (X.Payments_After = 1 and then X.Last_Payment_Amount = 1200.0,
         "immediate payoff");
      X := W.Extra_Payment_Effect (1200.0, 0.0, 12, 12, -1.0);
      Assert (X.Err.Kind = Invalid_Input, "negative extra");
   end Edges;

   procedure Goal_Compare_Edges is
      G : W.Goal_Result;
      C : W.Comparison_Result;
      T : constant W.Loan_Terms := (1200.0, 0.0, 12, 12, 0.0);
   begin
      C := W.Loan_Compare (T, T);
      Assert
        (C.Err.Kind = Ok and then C.Cheaper_Loan = W.Equal, "equal loans");
      C := W.Loan_Compare (T, (T with delta Fees => 10.0));
      Assert
        (C.Cheaper_Loan = W.First and then C.Cost_Difference = 10.0,
         "fees choose first");
      C := W.Loan_Compare ((T with delta Fees => -1.0), T);
      Assert (C.Err.Kind = Invalid_Input, "negative fees");
      G := W.Savings_Goal (1000.0, 1000.0, 0.0, 12, 12);
      Assert
        (G.Err.Kind = Ok
         and then G.Reached_Without_Deposits
         and then G.Deposit = 0.0,
         "start exactly reaches target");
      G := W.Savings_Goal (1000.0, -1.0, 0.0, 12, 12);
      Assert (G.Err.Kind = Invalid_Input, "negative start");
      G := W.Savings_Goal (0.0, 0.0, 0.0, 12, 12);
      Assert (G.Err.Kind = Invalid_Input, "zero target");
      G := W.Savings_Goal (1000.0, 0.0, 0.0, 12, 10_001);
      Assert (G.Err.Kind = Invalid_Input, "deposit count upper bound");
      G := W.Savings_Goal (1000.0, Long_Float'Last, 1000.0, 1, 10_000);
      Assert (G.Err.Kind = No_Value, "growth overflow");
   end Goal_Compare_Edges;

   procedure Replay_Extra_Goal (Line : String) is
      function F (N : Positive) return String
      is (Fixture_Reader.Field (Line, N));
      function V (N : Positive) return Long_Float
      is (Long_Float'Value (F (N)));
      function C (N : Positive) return W.Count
      is (W.Count'Value (F (N)));
      Kind : constant String := F (1);
   begin
      if Kind = "extra_payment_effect" then
         declare
            R : constant W.Extra_Result :=
              W.Extra_Payment_Effect (V (2), V (3), C (4), C (5), V (6));
         begin
            Assert (R.Err.Kind = Ok, Line);
            Assert (R.Payments_After = C (7), Line);
            Assert (R.Payments_Saved = C (5) - C (7), Line);
            Close (R.Interest_Saved, V (8), Line);
            --  The final residual uses the 1e-7 relative bound of
            --  tests/whole_task.rs::fixture_extra_payment.
            Close
              (R.Last_Payment_Amount,
               V (9),
               Line,
               1.0e-7 / Long_Float'Model_Epsilon);
         end;
      elsif Kind = "savings_goal" then
         declare
            R : constant W.Goal_Result :=
              W.Savings_Goal
                (V (2),
                 V (3),
                 V (4),
                 C (5),
                 C (6),
                 (if F (7) = "0" then End_Of_Period else Begin_Of_Period));
         begin
            Assert (R.Err.Kind = Ok, Line);
            Close (R.Deposit, V (8), Line);
            Close (R.Total_Deposits, V (9), Line);
            Close (R.Interest_Earned, V (10), Line);
            Close (R.Value_Of_Start, V (11), Line);
            Assert (R.Reached_Without_Deposits = (F (12) = "1"), Line);
         end;
      else
         Assert (False, "unknown goal or extra row");
      end if;
   end Replay_Extra_Goal;

   --  Given generated examples, when the helpers run, then every result
   --  field agrees with the independent reference.
   procedure Replay (Line : String) is
      function F (N : Positive) return String
      is (Fixture_Reader.Field (Line, N));
      function V (N : Positive) return Long_Float
      is (Long_Float'Value (F (N)));
      function C (N : Positive) return W.Count
      is (W.Count'Value (F (N)));
      Kind : constant String := F (1);
   begin
      if Kind = "loan_summary" then
         declare
            R : constant W.Summary_Result :=
              W.Loan_Summary (V (2), V (3), C (4), C (5), (2027, 1, 31));
         begin
            Assert (R.Err.Kind = Ok, Line);
            Close (R.Payment, V (6), Line);
            Close (R.Total_Paid, V (7), Line);
            Close (R.Total_Interest, V (8), Line);
            Close (R.First_Interest, V (9), Line);
            Close (R.First_Principal, V (10), Line);
         end;
      elsif Kind = "loan_compare" then
         declare
            R : constant W.Comparison_Result :=
              W.Loan_Compare
                ((V (2), V (3), C (4), C (5), V (6)),
                 (V (7), V (8), C (9), C (10), V (11)));
         begin
            Assert (R.Err.Kind = Ok, Line);
            Close (R.Payment_A, V (12), Line);
            Close (R.Payment_B, V (13), Line);
            Close (R.Total_Cost_A, V (14), Line);
            Close (R.Total_Cost_B, V (15), Line);
            Close (R.Payment_Difference, V (13) - V (12), Line);
            Close (R.Cost_Difference, V (15) - V (14), Line);
            Assert (R.Cheaper_Loan = W.Second, Line);
         end;
      else
         Replay_Extra_Goal (Line);
      end if;
   end Replay;
begin
   Status_Checks;
   Float_Checks;
   Edges;
   Goal_Compare_Edges;
   Ada.Text_IO.Open
     (File, Ada.Text_IO.In_File, "../../tests/fixtures/whole_task.tsv");
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
      begin
         if Line'Length > 0
           and then Line (Line'First) /= '#'
           and then Fixture_Reader.Field (Line, 1) /= "kind"
         then
            Replay (Line);
            Rows := Rows + 1;
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Assert (Rows = 17, "all whole-task reference cases");
   Assert
     (Ricemath_Finite_Math.C_Status.Status_Name (257) = "unknown",
      "status does not decode an argument");
   Assert
     (Ricemath_Finite_Math.C_Status.Error_Kind_Name (257) = "invalid_input",
      "kind decodes the argument");
end Whole_Task_Checks;
