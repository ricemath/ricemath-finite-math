with Ada.Text_IO;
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

   procedure Close (Got, Want : Long_Float; Label_Text : String) is
   begin
      Assert
        (abs (Got - Want)
         <= 65536.0
            * Long_Float'Model_Epsilon
            * Long_Float'Max (abs Want, 1.0),
         Label_Text);
   end Close;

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
      elsif Kind = "extra_payment_effect" then
         declare
            R : constant W.Extra_Result :=
              W.Extra_Payment_Effect (V (2), V (3), C (4), C (5), V (6));
         begin
            Assert (R.Err.Kind = Ok, Line);
            Assert (R.Payments_After = C (7), Line);
            Assert (R.Payments_Saved = C (5) - C (7), Line);
            Close (R.Interest_Saved, V (8), Line);
            Close (R.Last_Payment_Amount, V (9), Line);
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
         Assert (False, "unknown whole-task row");
      end if;
   end Replay;
begin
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
