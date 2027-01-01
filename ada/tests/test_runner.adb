with Ada.Command_Line;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ada.Exceptions;
with Ada.Numerics.Long_Elementary_Functions;
with Fixture_Reader;
with Solver_Tests;
with Doc_Tests;
with Finance_Checks;
with Linsys_Checks;
with Simplex_Checks;
with Markov_Checks;
with Parts_Checks;
with Tvm_Checks;
with Whole_Task_Checks;
with Ricemath_Finite_Math;
with Ricemath_Finite_Math.Libm64;

procedure Test_Runner is
   use type AUnit.Status;
   use Ricemath_Finite_Math;
   use AUnit.Assertions;
   package Libm64 renames Ricemath_Finite_Math.Libm64;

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

   procedure Test_Fixture_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      Cols : Natural;
      Dir  : constant String := "../../tests/fixtures/";
      procedure Check (Path : String) is
         Rows : constant Natural := Fixture_Reader.Count_Rows (Path, Cols);
      begin
         Assert (Cols = 9, "nine columns in " & Path);
         Assert
           (Rows = Fixture_Reader.Header_Row_Count (Path),
            "row count equals the header count of " & Path);
      end Check;
   begin
      Check (Dir & "finite.tsv");
      Check (Dir & "finite_f32.tsv");
   end Test_Fixture_Rows;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      Path : constant String := "../../target/ada/bad_row.tsv";
      File : Ada.Text_IO.File_Type;
      Cols : Natural;
      Dummy : Natural;
      Found : Boolean;
      Value : Long_Float;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      begin
         Dummy := Fixture_Reader.Count_Rows (Path, Cols);
         Assert (False, "a bad row must raise");
      exception
         when E : Fixture_Reader.Fixture_Error =>
            Assert
              (Ada.Exceptions.Exception_Message (E)
               = Path & ":4: 1 fields, want 2",
               "the error names the line");
      end;
      Value := Fixture_Reader.Parse_Float ("NaN", Found);
      Assert (Found and then Value /= Value, "NaN");
      Value := Fixture_Reader.Parse_Float ("-inf", Found);
      Assert (Found and then Value < Long_Float'First, "-inf");
      Value := Fixture_Reader.Parse_Float ("", Found);
      Assert (not Found, "empty field");
   end Test_Bad_Row;

   procedure Test_Libm64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      package EF renames Ada.Numerics.Long_Elementary_Functions;
      Eps : constant Long_Float := Long_Float'Model_Epsilon;
      X   : Long_Float := -700.0;
   begin
      Assert (Libm64.Exp (0.0) = 1.0, "exp 0");
      Assert (Libm64.Log (1.0) = 0.0, "log 1");
      Assert (Libm64.Exp (-800.0) = 0.0, "exp underflow");
      Assert (Libm64.Sqrt (2.0) = EF.Sqrt (2.0), "sqrt 2");
      --  Given domain edges, helpers retain IEEE special values.
      Assert (Libm64.Log (0.0) < Long_Float'First, "log zero");
      Assert (Libm64.Exp (800.0) > Long_Float'Last, "exp overflow");
      Assert (Libm64.Log (-1.0) /= Libm64.Log (-1.0), "log negative");
      Assert (Libm64.Sqrt (-1.0) /= Libm64.Sqrt (-1.0), "sqrt negative");
      Assert (Libm64.Scalbn (1.5, 3) = 12.0, "scale up");
      Assert (Libm64.Scalbn (1.5, -3) = 0.1875, "scale down");
      while X < 700.0 loop
         Assert
           (Fixture_Reader.Within (Libm64.Exp (X), EF.Exp (X), 2.0, Eps,
              EF.Exp (X)),
            "exp near the system value");
         X := X + 7.3;
      end loop;
      X := 1.0e-300;
      while X < 1.0e300 loop
         Assert
           (Fixture_Reader.Within (Libm64.Log (X), EF.Log (X), 2.0, Eps,
              abs EF.Log (X)),
            "log near the system value");
         X := X * 3.7;
      end loop;
   end Test_Libm64;

   procedure Test_Finance (T : in out AUnit.Test_Cases.Test_Case'Class) is
      procedure Time64 is new Tvm_Checks (Long_Float);
      procedure Time32 is new Tvm_Checks (Float);
      procedure Check64 is new Finance_Checks (Long_Float);
      procedure Check32 is new Finance_Checks (Float);
      procedure Linear64 is new Linsys_Checks (Long_Float);
      procedure Linear32 is new Linsys_Checks (Float);
      procedure Parts64 is new Parts_Checks (Long_Float);
      procedure Parts32 is new Parts_Checks (Float);
      procedure Chain64 is new Markov_Checks (Long_Float);
      procedure Chain32 is new Markov_Checks (Float);
   begin
      Whole_Task_Checks;
      Simplex_Checks ("../../tests/data/simplex_cases.tsv");
      Linear64 ("../../tests/fixtures/finite.tsv");
      Linear32 ("../../tests/fixtures/finite_f32.tsv");
      Parts64 ("../../tests/fixtures/finite.tsv");
      Parts32 ("../../tests/fixtures/finite_f32.tsv");
      Chain64 ("../../tests/fixtures/finite.tsv");
      Chain32 ("../../tests/fixtures/finite_f32.tsv");
      Time64 ("../../tests/fixtures/finite.tsv");
      Time32 ("../../tests/fixtures/finite_f32.tsv");
      Check64 ("../../tests/fixtures/finite.tsv");
      Check32 ("../../tests/fixtures/finite_f32.tsv");
   end Test_Finance;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Finance'Unrestricted_Access, "finance fixtures and properties, both types");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Fixture_Rows'Unrestricted_Access, "fixture row counts");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Bad_Row'Unrestricted_Access, "bad row names the line");
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_Libm64'Unrestricted_Access, "Ada float helpers, system values");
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
   Solver_Case : aliased Solver_Tests.Test_Case;
   Doc_Case : aliased Doc_Tests.Test_Case;
   Main_Suite : aliased AUnit.Test_Suites.Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      Main_Suite.Add_Test (Error_Case'Unchecked_Access);
      Main_Suite.Add_Test (Solver_Case'Unchecked_Access);
      Main_Suite.Add_Test (Doc_Case'Unchecked_Access);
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
