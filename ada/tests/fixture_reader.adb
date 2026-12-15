with Ada.Characters.Handling;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture_Reader is
   use type Interfaces.Unsigned_64;

   function To_Bits is new
     Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   Tab : constant Character := Character'Val (9);

   function Tab_Count (Line : String) return Natural is
      N : Natural := 0;
   begin
      for C of Line loop
         if C = Tab then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Tab_Count;

   function Image (N : Natural) return String is
      S : constant String := Natural'Image (N);
   begin
      return S (S'First + 1 .. S'Last);
   end Image;

   function Count_Rows (Path : String; Columns : out Natural) return Natural is
      File : Ada.Text_IO.File_Type;
      Line_No : Natural := 0;
      Rows    : Natural := 0;
      Have_Header : Boolean := False;
   begin
      Columns := 0;
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Line_No := Line_No + 1;
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif not Have_Header then
               Have_Header := True;
               Columns := Tab_Count (Line) + 1;
            elsif Tab_Count (Line) + 1 /= Columns then
               Ada.Text_IO.Close (File);
               raise Fixture_Error
                 with
                   Path
                   & ":"
                   & Image (Line_No)
                   & ": "
                   & Image (Tab_Count (Line) + 1)
                   & " fields, want "
                   & Image (Columns);
            else
               Rows := Rows + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Rows;
   end Count_Rows;

   function Field (Line : String; Index : Positive) return String is
      First : Natural := Line'First;
      Count : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = Tab then
            if Count = Index then
               return Line (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      if Count = Index then
         return Line (First .. Line'Last);
      end if;
      raise Fixture_Error with "no field " & Image (Index);
   end Field;

   function Parse_Float (Text : String; Found : out Boolean) return Long_Float
   is
      Low : constant String := Ada.Characters.Handling.To_Lower (Text);
   begin
      Found := True;
      if Low = "" or else Low = "-" then
         Found := False;
         return 0.0;
      elsif Low = "nan" then
         return From_Bits (16#7FF8_0000_0000_0000#);
      elsif Low in "inf" | "+inf" | "infinity" | "+infinity" then
         return From_Bits (16#7FF0_0000_0000_0000#);
      elsif Low in "-inf" | "-infinity" then
         return From_Bits (16#FFF0_0000_0000_0000#);
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number " & Text;
   end Parse_Float;

   function Header_Row_Count (Path : String) return Natural is
      File : Ada.Text_IO.File_Type;
      Tail : constant String := " rows;";
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Last : Natural := 0;
         begin
            for I in Line'First .. Line'Last - Tail'Length + 1 loop
               if Line (I .. I + Tail'Length - 1) = Tail then
                  Last := I - 1;
                  exit;
               end if;
            end loop;
            if Last > 0 then
               declare
                  First : Natural := Last;
               begin
                  while First > Line'First and then Line (First - 1) in '0' .. '9'
                  loop
                     First := First - 1;
                  end loop;
                  Ada.Text_IO.Close (File);
                  return Natural'Value (Line (First .. Last));
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      raise Fixture_Error with Path & ": no row count in the header";
   end Header_Row_Count;

   function Within
     (Y, O, K, Eps, Scale : Long_Float; Slack : Long_Float := 0.0)
      return Boolean is
   begin
      if To_Bits (Y) = To_Bits (O) or else (Y /= Y and then O /= O) then
         return True;
      end if;
      return abs (Y - O) <= K * Eps * Scale + Slack;
   end Within;

end Fixture_Reader;
