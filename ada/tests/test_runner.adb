with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with Ada.Command_Line;
with Error_Tests;

procedure Test_Runner is
   use type AUnit.Status;

   Error_Case : aliased Error_Tests.Test_Case;
   Main_Suite : aliased AUnit.Test_Suites.Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      Main_Suite.Add_Test (Error_Case'Unchecked_Access);
      return Main_Suite'Unchecked_Access;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Ada.Command_Line.Set_Exit_Status
     (if Run (Reporter) = AUnit.Success
      then Ada.Command_Line.Success
      else Ada.Command_Line.Failure);
end Test_Runner;
