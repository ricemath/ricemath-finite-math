with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Finite_Math.Simplex;
procedure Simplex_Checks (Path : String) is
   use Ricemath_Finite_Math;
   package S renames Ricemath_Finite_Math.Simplex;
   use type S.Lp_Status;

   Steps : Natural := 0;
   Pivots_Seen : Natural := 0;

   procedure Tick (T : S.Tableau; E, L : Integer) is
      pragma Unreferenced (T);
   begin
      Steps := Steps + 1;
      if E >= 0 and then L >= 0 then
         Pivots_Seen := Pivots_Seen + 1;
      end if;
   end Tick;

   function Parse (Tok : String) return S.Frac is
      F : S.Frac;
      E : Error;
      Slash : Natural := 0;
   begin
      for I in Tok'Range loop
         if Tok (I) = '/' then
            Slash := I;
         end if;
      end loop;
      if Slash = 0 then
         S.Make (Long_Long_Integer'Value (Tok), 1, F, E);
      else
         S.Make
           (Long_Long_Integer'Value (Tok (Tok'First .. Slash - 1)),
            Long_Long_Integer'Value (Tok (Slash + 1 .. Tok'Last)), F, E);
      end if;
      Assert (E.Kind = Ok, "parse " & Tok);
      return F;
   end Parse;

   function Count_Tokens (Text : String) return Natural is
      N : Natural := 0;
      In_Tok : Boolean := False;
   begin
      for Ch of Text loop
         if Ch /= ' ' and then not In_Tok then
            N := N + 1;
         end if;
         In_Tok := Ch /= ' ';
      end loop;
      return N;
   end Count_Tokens;

   function Token (Text : String; K : Positive) return String is
      Seen : Natural := 0;
      Start : Natural := 0;
   begin
      for I in Text'Range loop
         if Text (I) /= ' ' and then (I = Text'First or else Text (I - 1) = ' ') then
            Seen := Seen + 1;
            Start := I;
         end if;
         if Seen = K and then (I = Text'Last or else Text (I + 1) = ' ') then
            return Text (Start .. I);
         end if;
      end loop;
      return "";
   end Token;

   function Fracs (Text : String) return S.Frac_Vector is
      V : S.Frac_Vector (0 .. Count_Tokens (Text) - 1);
   begin
      for I in V'Range loop
         V (I) := Parse (Token (Text, I + 1));
      end loop;
      return V;
   end Fracs;

   function Rels (Text : String) return S.Relation_Vector is
      V : S.Relation_Vector (0 .. Count_Tokens (Text) - 1);
   begin
      for I in V'Range loop
         declare
            Tok : constant String := Token (Text, I + 1);
         begin
            V (I) := (if Tok = "<=" then S.Less_Equal
                      elsif Tok = ">=" then S.Greater_Equal else S.Equal);
         end;
      end loop;
      return V;
   end Rels;

   procedure Check_Optimal
     (Line : String; R : S.Lp_Result; Rel : S.Relation_Vector;
      A, B : S.Frac_Vector; Want : S.Frac)
   is
      N : constant Natural := R.N;
      By : S.Frac := S.From_Int (0);
      function Plus (X, Y : S.Frac) return S.Frac renames S.Add_Exact;
      function Times (X, Y : S.Frac) return S.Frac renames S.Mul_Exact;
   begin
      Assert (R.Status = S.Optimal, "optimal: " & Line);
      Assert (S.Compare (R.Objective, Want) = 0, "objective: " & Line);
      for I in 0 .. R.M - 1 loop
         declare
            Ax : S.Frac := S.From_Int (0);
         begin
            for J in 0 .. N - 1 loop
               Ax := Plus (Ax, Times (A (A'First + I * N + J), R.X (J)));
            end loop;
            declare
               D : constant S.Frac :=
                 Plus (B (B'First + I), Times (S.From_Int (-1), Ax));
               Sg : constant Integer := S.Sign (D);
            begin
               Assert (S.Compare (D, R.Slack (I)) = 0, "slack: " & Line);
               Assert
                 ((case Rel (Rel'First + I) is
                     when S.Less_Equal => Sg >= 0,
                     when S.Greater_Equal => Sg <= 0,
                     when S.Equal => Sg = 0),
                  "row: " & Line);
            end;
            By := Plus (By, Times (B (B'First + I), R.Dual (I)));
            Assert (S.Sign (Times (R.Dual (I), R.Slack (I))) = 0,
                    "dual slackness: " & Line);
         end;
      end loop;
      for J in 0 .. N - 1 loop
         Assert (S.Sign (R.X (J)) >= 0, "x >= 0: " & Line);
         Assert (S.Sign (Times (R.X (J), R.Reduced_Cost (J))) = 0,
                 "x slackness: " & Line);
      end loop;
      Assert (S.Compare (By, R.Objective) = 0, "strong duality: " & Line);
   end Check_Optimal;

   procedure Replay is
      File  : Ada.Text_IO.File_Type;
      Count : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               declare
                  C : constant S.Frac_Vector :=
                    Fracs (Fixture_Reader.Field (Line, 5));
                  A : constant S.Frac_Vector :=
                    Fracs (Fixture_Reader.Field (Line, 6));
                  Rel : constant S.Relation_Vector :=
                    Rels (Fixture_Reader.Field (Line, 7));
                  B : constant S.Frac_Vector :=
                    Fracs (Fixture_Reader.Field (Line, 8));
                  Kind : constant S.Sense :=
                    (if Fixture_Reader.Field (Line, 2) = "max"
                     then S.Maximize else S.Minimize);
                  Tag : constant String := Fixture_Reader.Field (Line, 1);
                  R : S.Lp_Result;
                  E : Error;
               begin
                  Pivots_Seen := 0;
                  S.Solve (Kind, C, A, Rel, B, R, E, Tick'Unrestricted_Access);
                  Assert (E.Kind = Ok, "no error: " & Line);
                  Assert (Pivots_Seen < 10_000, "pivot limit: " & Line);
                  Count := Count + 1;
                  if Tag = "infeasible" then
                     Assert (R.Status = S.Infeasible, "infeasible: " & Line);
                  elsif Tag = "unbounded" then
                     Assert (R.Status = S.Unbounded, "unbounded: " & Line);
                  else
                     Check_Optimal
                       (Line, R, Rel, A, B,
                        Parse (Fixture_Reader.Field (Line, 9)));
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Count >= 120, "at least 120 cases");
   end Replay;

   procedure Textbook is
      R : S.Lp_Result;
      E : Error;
   begin
      Steps := 0;
      S.Solve
        (S.Maximize,
         [S.From_Int (3), S.From_Int (5)],
         [S.From_Int (1), S.From_Int (0), S.From_Int (0), S.From_Int (2),
          S.From_Int (3), S.From_Int (2)],
         [S.Less_Equal, S.Less_Equal, S.Less_Equal],
         [S.From_Int (4), S.From_Int (12), S.From_Int (18)], R, E,
         Tick'Unrestricted_Access);
      Assert (E.Kind = Ok and then R.Status = S.Optimal, "textbook solves");
      Assert (S.Image (R.Objective) = "36", "objective 36");
      Assert (S.Image (R.Dual (1)) = "3/2" and then S.Image (R.Dual (2)) = "1",
              "shadow prices");
      Assert (not R.Alternative_Optima, "unique optimum");
      Assert (Steps = R.Pivots + 1, "one callback per tableau and the end");
      Assert (abs (S.To_Float (R.Dual (1)) - 1.5) < 1.0e-15, "float of 3/2");
   end Textbook;

   --  Given the existing textbook LP exercise, when coefficients round-trip
   --  through the floating API, then solving retains the exact optimum.
   procedure Float_Route is
      C : S.Frac_Vector := Fracs ("3 5");
      A : S.Frac_Vector := Fracs ("1 0 0 2 3 2");
      B : S.Frac_Vector := Fracs ("4 12 18");
      R : S.Lp_Result;
      E : Error;
      procedure Convert (V : in out S.Frac_Vector) is
      begin
         for F of V loop
            declare
               X : constant Long_Float := S.To_Float (F);
            begin
               S.From_Float (X, F, E);
               Assert (E.Kind = Ok, "float input conversion");
            end;
         end loop;
      end Convert;
   begin
      Convert (C);
      Convert (A);
      Convert (B);
      S.Solve (S.Maximize, C, A,
               [S.Less_Equal, S.Less_Equal, S.Less_Equal], B, R, E);
      Assert (E.Kind = Ok and then R.Status = S.Optimal, "float route solves");
      Assert (S.To_Float (R.Objective) = 36.0, "float objective");
   end Float_Route;

   procedure Invalid is
      One : constant S.Frac := S.From_Int (1);
      R : S.Lp_Result;
      E : Error;
      F : S.Frac;
      Empty : S.Frac_Vector (1 .. 0);
      Found : Boolean;
   begin
      S.Solve (S.Maximize, Empty, Empty, [S.Less_Equal], [One], R, E);
      Assert (E.Kind = Invalid_Input and then E.Name.Data = "c", "empty c");
      S.Solve (S.Maximize, [One], [One, One], [S.Less_Equal], [One], R, E);
      Assert (E.Kind = Length_Mismatch and then E.Slice.Data = "a", "bad a");
      S.Solve (S.Maximize, [One], [One], Rels (""), [One], R, E);
      Assert (E.Kind = Length_Mismatch and then E.Slice.Data = "relations",
              "bad relations");
      S.Make (1, 0, F, E);
      Assert (E.Kind = Invalid_Input, "zero denominator");
      S.From_Float (Fixture_Reader.Parse_Float ("inf", Found), F, E);
      Assert (E.Kind = Invalid_Input, "infinite float");
   end Invalid;
begin
   Replay;
   Textbook;
   Float_Route;
   Invalid;
end Simplex_Checks;
