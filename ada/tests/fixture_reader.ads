--  Test code: reads the .tsv files of tests/fixtures/ and replays rows.

package Fixture_Reader is

   Fixture_Error : exception;
   --  The message names the file and the line number.

   function Count_Rows (Path : String; Columns : out Natural) return Natural;
   --  Lines that start with # are skipped. The first other line gives the
   --  column names. Every row must have the same field count.

   function Field (Line : String; Index : Positive) return String;
   --  The tab-separated field Index (1 is the first) of Line.

   function Parse_Float (Text : String; Found : out Boolean) return Long_Float;
   --  "-" and an empty field give Found False. Accepts NaN, inf, +inf, -inf
   --  and Infinity in any letter case.

   function Header_Row_Count (Path : String) return Natural;
   --  The number N of the header text "; N rows;".

   function Within
     (Y, O, K, Eps, Scale : Long_Float; Slack : Long_Float := 0.0)
      return Boolean;
   --  Equal bits (both NaN counts as equal) or |Y - O| <= K * Eps * Scale
   --  + Slack.

end Fixture_Reader;
