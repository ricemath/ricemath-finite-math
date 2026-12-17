--  Ports of the Rust tests of src/solver.rs, for Long_Float and Float.

with AUnit.Test_Cases;

package Solver_Tests is

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   procedure Register_Tests (T : in out Test_Case);

   overriding
   function Name (T : Test_Case) return AUnit.Message_String;

end Solver_Tests;
