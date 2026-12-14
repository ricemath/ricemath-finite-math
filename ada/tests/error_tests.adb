with Ada.Text_IO;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Finite_Math;
with Ricemath_Finite_Math.Types;

package body Error_Tests is

   use Ricemath_Finite_Math;
   use AUnit.Assertions;

   package Float_Types is new Ricemath_Finite_Math.Types (Float);
   package Long_Types is new Ricemath_Finite_Math.Types (Long_Float);

   function Cargo_Version return String is
      File   : Ada.Text_IO.File_Type;
      Prefix : constant String := "version = """;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../../Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > Prefix'Length
              and then Line (Line'First .. Line'First + Prefix'Length - 1)
                       = Prefix
            then
               Ada.Text_IO.Close (File);
               return
                 Ada.Strings.Fixed.Trim
                   (Line (Line'First + Prefix'Length .. Line'Last - 1),
                    Ada.Strings.Both);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Cargo_Version;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Message (Invalid_Input_Error ("rate", "must be finite"))
         = "invalid input rate: must be finite",
         "invalid input");
      Assert
        (Message (Length_Mismatch_Error ("out", 12, 7))
         = "slice out has length 7, the dimensions need 12",
         "length mismatch");
      Assert (Message (Singular_Error) = "the matrix is singular", "singular");
      Assert
        (Message (No_Value_Error ("overflow")) = "no value: overflow",
         "no value");
      Assert
        (Message (No_Solution_Error ("no sign change"))
         = "no solution: no sign change",
         "no solution");
      Assert
        (Message
           (Batch_Error'
              (Kind     => Batch_Length_Mismatch,
               Slice    => To_Text ("a"),
               Expected => 4,
               Found    => 0))
         = "slice a has length 0, expected 4",
         "batch");
   end Test_Texts;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Float_Period : constant Float_Types.Period := (others => <>);
      Long_Period  : constant Long_Types.Period := (others => <>);
   begin
      pragma Warnings
        (Off, "condition is always True", Reason => "constant check");
      Assert (Batch_Chunk = 64, "Batch_Chunk");
      pragma Warnings (On, "condition is always True");
      Assert (Float_Types.Factor (End_Of_Period) = 0.0, "Float end");
      Assert (Float_Types.Factor (Begin_Of_Period) = 1.0, "Float begin");
      Assert (Long_Types.Factor (End_Of_Period) = 0.0, "Long end");
      Assert (Long_Types.Factor (Begin_Of_Period) = 1.0, "Long begin");
      Assert (Float_Period.Number = 1, "Float period");
      Assert (Long_Period.Number = 1, "Long period");
   end Test_Constants;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Version'Access, "Version equals Cargo.toml");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Texts'Access, "error texts equal the Rust Display text");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Constants'Access, "public constants, both float types");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Errors and constants");
   end Name;

end Error_Tests;
