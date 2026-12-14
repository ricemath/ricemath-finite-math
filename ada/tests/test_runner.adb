with Ada.Command_Line;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Finite_Math;

procedure Test_Runner is
   use type AUnit.Status;
   use Ricemath_Finite_Math;
   use AUnit.Assertions;

   package Float_Types is new Ricemath_Finite_Math.Types (Float);
   package Long_Types is new Ricemath_Finite_Math.Types (Long_Float);

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   procedure Register_Tests (T : in out Test_Case);

   overriding
   function Name (T : Test_Case) return AUnit.Message_String;

   function Cargo_Version return String is
      File   : Ada.Text_IO.File_Type;
      Prefix : constant String := "version = """;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../../Cargo.toml");
      loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > Prefix'Length
              and then Line (Line'First .. Line'First + Prefix'Length - 1)
                       = Prefix
            then
               Ada.Text_IO.Close (File);
               return Line (Line'First + Prefix'Length .. Line'Last - 1);
            end if;
         end;
      end loop;
   end Cargo_Version;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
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

   procedure Test_Length_Edges (T : in out AUnit.Test_Cases.Test_Case'Class) is
      Last_Image : constant String := Natural'Image (Natural'Last);
      Last_Text  : constant String :=
        Last_Image (Last_Image'First + 1 .. Last_Image'Last);
      Long_Name  : constant String (1 .. Max_Text) := (others => 'a');
   begin
      Assert
        (Message (Length_Mismatch_Error ("", 0, 0))
         = "slice  has length 0, the dimensions need 0",
         "zero lengths and empty name");
      Assert
        (Message
           (Length_Mismatch_Error (Long_Name, Natural'Last, Natural'Last))
         = "slice "
           & Long_Name
           & " has length "
           & Last_Text
           & ", the dimensions need "
           & Last_Text,
         "maximum lengths and name");
      Assert
        (Message
           (Batch_Error'
              (Kind     => Batch_Length_Mismatch,
               Slice    => To_Text (Long_Name),
               Expected => Natural'Last,
               Found    => Natural'Last))
         = "slice "
           & Long_Name
           & " has length "
           & Last_Text
           & ", expected "
           & Last_Text,
         "batch maximum lengths and name");
   end Test_Length_Edges;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
   begin
      pragma Warnings (Off, "condition is always True", Reason => "constant");
      Assert (Batch_Chunk = 64, "Batch_Chunk");
      pragma Warnings (On, "condition is always True");
      Assert (Float_Types.Factor (End_Of_Period) = 0.0, "Float end");
      Assert (Float_Types.Factor (Begin_Of_Period) = 1.0, "Float begin");
      Assert (Long_Types.Factor (End_Of_Period) = 0.0, "Long end");
      Assert (Long_Types.Factor (Begin_Of_Period) = 1.0, "Long begin");
   end Test_Constants;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
      AUnit.Test_Cases.Registration.Register_Routine
        (T,
         Test_Texts'Unrestricted_Access,
         "error texts equal the Rust Display text");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Length_Edges'Unrestricted_Access, "length text boundaries");
      AUnit.Test_Cases.Registration.Register_Routine
        (T,
         Test_Constants'Unrestricted_Access,
         "public constants, both float types");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
   begin
      return AUnit.Format ("Errors and constants");
   end Name;

   Error_Case : aliased Test_Case;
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
