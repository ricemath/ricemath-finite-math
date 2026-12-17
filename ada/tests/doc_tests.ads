--  Checks of docs/ada.md, the example and ada/alire.toml.

with AUnit.Test_Cases;

package Doc_Tests is

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   procedure Register_Tests (T : in out Test_Case);

   overriding
   function Name (T : Test_Case) return AUnit.Message_String;

   function First_Difference (Left, Right : String) return Natural;
   --  The number of the first line that differs, or 0 when equal.

end Doc_Tests;
