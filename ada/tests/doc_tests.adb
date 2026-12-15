with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Savings_Demo;

package body Doc_Tests is

   use AUnit.Assertions;

   Page  : constant String := "../../docs/ada.md";
   Alire : constant String := "../alire.toml";
   LF    : constant Character := ASCII.LF;

   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);

   function Lines_Of (Text : String) return Line_Vectors.Vector is
      Result : Line_Vectors.Vector;
      First  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = LF then
            Result.Append (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      if First <= Text'Last then
         Result.Append (Text (First .. Text'Last));
      end if;
      return Result;
   end Lines_Of;

   function Read_Lines (Path : String) return Line_Vectors.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Line_Vectors.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_Lines;

   function Join (Lines : Line_Vectors.Vector) return String is
      Result : String (1 .. 200_000);
      Last   : Natural := 0;
   begin
      for L of Lines loop
         Result (Last + 1 .. Last + L'Length) := L;
         Last := Last + L'Length;
         Result (Last + 1) := LF;
         Last := Last + 1;
      end loop;
      return Result (1 .. Last);
   end Join;

   function First_Difference (Left, Right : String) return Natural is
      A : constant Line_Vectors.Vector := Lines_Of (Left);
      B : constant Line_Vectors.Vector := Lines_Of (Right);
   begin
      for I in 1 .. Natural'Max (Natural (A.Length), Natural (B.Length)) loop
         if I > Natural (A.Length)
           or else I > Natural (B.Length)
           or else A (I) /= B (I)
         then
            return I;
         end if;
      end loop;
      return 0;
   end First_Difference;

   function Fence_After
     (Lines : Line_Vectors.Vector; Marker : String) return String
   is
      Result : Line_Vectors.Vector;
      Found  : Boolean := False;
      Inside : Boolean := False;
   begin
      for L of Lines loop
         if Inside then
            exit when L = "```";
            Result.Append (L);
         elsif Found then
            Inside := L'Length >= 3 and then L (L'First .. L'First + 2) = "```";
         else
            Found := L = Marker;
         end if;
      end loop;
      Assert (Found, "marker in the page: " & Marker);
      return Join (Result);
   end Fence_After;

   procedure Same_Text (Expected, Found, What : String) is
      Line : constant Natural := First_Difference (Expected, Found);
   begin
      Assert
        (Line = 0,
         What & ": line" & Natural'Image (Line) & " differs from the page");
   end Same_Text;

   procedure Test_Output (T : in out AUnit.Test_Cases.Test_Case'Class) is
      Shown : constant String :=
        Fence_After
          (Read_Lines (Page),
           "<!-- expected output of ada/examples/savings.adb -->");
   begin
      Same_Text (Shown, Savings_Demo.Report, "example output");
   end Test_Output;

   procedure Test_Code (T : in out AUnit.Test_Cases.Test_Case'Class) is
      Shown : constant String :=
        Fence_After
          (Read_Lines (Page),
           "<!-- code of ada/examples/savings_demo.adb -->");
   begin
      Same_Text
        (Shown,
         Join (Read_Lines ("../examples/savings_demo.adb")),
         "example code");
   end Test_Code;

   procedure Test_Changed_Line
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      Shown   : constant String := Savings_Demo.Report;
      Changed : String := Shown;
      Second  : constant Natural := Ada.Strings.Fixed.Index (Shown, "payment");
   begin
      --  Given one changed character in the second output line.
      Changed (Second + 9) := '7';
      Assert (First_Difference (Shown, Shown) = 0, "equal text");
      Assert
        (First_Difference (Shown, Changed) = 2,
         "the test names line 2 for a change in line 2");
   end Test_Changed_Line;

   type Name_List is array (Positive range <>) of access constant String;

   function N (S : String) return access constant String
   is (new String'(S));

   Names : constant Name_List :=
     [N ("Fv"), N ("Pv"), N ("Pmt"), N ("Nper"), N ("Rate"), N ("Ipmt"),
      N ("Ppmt"), N ("Npv"), N ("Irr"), N ("Mirr"), N ("Simple_Interest"),
      N ("Compound_Amount"), N ("Continuous_Amount"), N ("Effective_Rate"),
      N ("Nominal_Rate"), N ("Time_To_Multiple"), N ("Annuity_Pv"),
      N ("Annuity_Fv"), N ("Growing_Annuity_Pv"), N ("Perpetuity"),
      N ("Growing_Perpetuity"), N ("Sinking_Fund_Payment"), N ("Schedule"),
      N ("Balance_After"), N ("Total_Interest"), N ("Total_Paid"),
      N ("Straight_Line"), N ("Declining_Balance"),
      N ("Double_Declining_Balance"), N ("Sum_Of_Years_Digits"), N ("Add"),
      N ("Multiply"), N ("Power"), N ("Determinant"), N ("Solve"),
      N ("Inverse"), N ("Is_Row_Stochastic"), N ("Distribution_After"),
      N ("Stationary_Distribution"), N ("Fundamental_Matrix"),
      N ("Expected_Steps"), N ("Absorption_Probabilities")];

   procedure Test_Functions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      Text   : constant String := Join (Read_Lines (Page));
      Labels : constant Name_List :=
        [N ("**Call:**"), N ("**Units and limits:**"), N ("**Errors:**"),
         N ("**Example:**")];
      use Ada.Strings.Fixed;
   begin
      Assert (Names'Length = 42, "42 public functions");
      for Item of Names loop
         declare
            Head  : constant String := LF & "### `" & Item.all & "`" & LF;
            Start : constant Natural := Index (Text, Head);
         begin
            Assert (Start > 0, "section for " & Item.all);
            declare
               Rest : constant String := Text (Start + 1 .. Text'Last);
               Stop : constant Natural := Index (Rest, LF & "#", Rest'First + 4);
               Body_Text : constant String :=
                 (if Stop = 0 then Rest else Rest (Rest'First .. Stop));
            begin
               for Label of Labels loop
                  Assert
                    (Index (Body_Text, Label.all) > 0,
                     Item.all & " has " & Label.all);
               end loop;
            end;
         end;
      end loop;
   end Test_Functions;

   procedure Test_Alire (T : in out AUnit.Test_Cases.Test_Case'Class) is
      Lines : constant Line_Vectors.Vector := Read_Lines (Alire);
      Prefix : constant String := "description = """;
      Fields : constant Name_List :=
        [N ("long-description = """), N ("website = "),
         N ("authors = [""Kevin J. Rice""]"),
         N ("maintainers = [""Kevin J. Rice <info@ricemath.com>""]"),
         N ("maintainers-logins = [""justanyone""]"), N ("licenses = "),
         N ("tags = ")];

      function Has (Start : String) return Boolean is
      begin
         for L of Lines loop
            if L'Length >= Start'Length
              and then L (L'First .. L'First + Start'Length - 1) = Start
            then
               return True;
            end if;
         end loop;
         return False;
      end Has;
   begin
      for Field of Fields loop
         Assert (Has (Field.all), "alire.toml has " & Field.all);
      end loop;
      for L of Lines loop
         if L'Length > Prefix'Length
           and then L (L'First .. L'First + Prefix'Length - 1) = Prefix
         then
            Assert
              (L'Length - Prefix'Length - 1 <= 72,
               "description has at most 72 characters");
            return;
         end if;
      end loop;
      Assert (False, "alire.toml has a description");
   end Test_Alire;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Output'Access, "example output equals page");
      Register_Routine (T, Test_Code'Access, "example code equals page");
      Register_Routine
        (T, Test_Changed_Line'Access, "a changed line is named");
      Register_Routine
        (T, Test_Functions'Access, "each public function is in the page");
      Register_Routine (T, Test_Alire'Access, "alire.toml fields");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Page, example and index text"));

end Doc_Tests;
