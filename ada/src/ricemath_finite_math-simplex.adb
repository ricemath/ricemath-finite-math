with Ada.Strings.Fixed;

package body Ricemath_Finite_Math.Simplex is
   use type Big.Big_Integer;

   Overflow    : exception;
   Pivot_Limit : constant := 200_000;
   Limit       : constant Big.Big_Integer := Big.To_Big_Integer (2)**127;

   package Conv is new Big.Signed_Conversions (Long_Long_Integer);

   function Big_Of (N : Long_Long_Integer) return Big.Big_Integer
   is (Conv.To_Big_Integer (N));

   function Signum (X : Big.Big_Integer) return Integer
   is (if X < Big.To_Big_Integer (0)
       then -1
       elsif X > Big.To_Big_Integer (0)
       then 1
       else 0);

   function Fit (N, D : Big.Big_Integer) return Frac is
      G : constant Big.Big_Integer := Big.Greatest_Common_Divisor (N, D);
      R : Frac := (Num => N / G, Den => D / G);
   begin
      if Signum (R.Den) < 0 then
         R := (Num => -R.Num, Den => -R.Den);
      end if;
      if abs R.Num >= Limit or else R.Den >= Limit then
         raise Overflow;
      end if;
      return R;
   end Fit;

   function Is_Zero (F : Frac) return Boolean
   is (Signum (F.Num) = 0);
   function Neg (F : Frac) return Frac
   is (Num => -F.Num, Den => F.Den);
   function Add (A, B : Frac) return Frac
   is (Fit (A.Num * B.Den + B.Num * A.Den, A.Den * B.Den));
   function Sub (A, B : Frac) return Frac
   is (Add (A, Neg (B)));
   function Mul (A, B : Frac) return Frac
   is (Fit (A.Num * B.Num, A.Den * B.Den));
   function Div (A, B : Frac) return Frac
   is (Fit (A.Num * B.Den, A.Den * B.Num));

   function Sign (F : Frac) return Integer
   is (Signum (F.Num));

   function Add_Exact (A, B : Frac) return Frac is
   begin
      return Add (A, B);
   exception
      when Overflow =>
         raise Constraint_Error with "exact fraction overflow";
   end Add_Exact;

   function Mul_Exact (A, B : Frac) return Frac is
   begin
      return Mul (A, B);
   exception
      when Overflow =>
         raise Constraint_Error with "exact fraction overflow";
   end Mul_Exact;

   function Compare (A, B : Frac) return Integer is
      L : constant Big.Big_Integer := A.Num * B.Den;
      R : constant Big.Big_Integer := B.Num * A.Den;
   begin
      return (if L < R then -1 elsif L > R then 1 else 0);
   end Compare;

   function From_Int (N : Long_Long_Integer) return Frac
   is (Num => Big_Of (N), Den => Big.To_Big_Integer (1));

   procedure Make (Num, Den : Long_Long_Integer; F : out Frac; Err : out Error)
   is
   begin
      F := Zero;
      Err := (Kind => Ok);
      if Den = 0 then
         Err := Invalid_Input_Error ("den", "must not be 0");
      else
         F := Fit (Big_Of (Num), Big_Of (Den));
      end if;
   end Make;

   procedure From_Float (X : Long_Float; F : out Frac; Err : out Error) is
      Two : constant Big.Big_Integer := Big_Of (2);
   begin
      F := Zero;
      Err := (Kind => Ok);
      if not (X >= Long_Float'First and then X <= Long_Float'Last) then
         Err := Invalid_Input_Error ("x", "must be finite");
      elsif X /= 0.0 then
         declare
            Fr : constant Long_Float := Long_Float'Fraction (X);
            Ex : constant Integer := Long_Float'Exponent (X) - 53;
            M  : Long_Long_Integer :=
              Long_Long_Integer (Long_Float'Scaling (Fr, 53));
            E  : Integer := Ex;
         begin
            while M mod 2 = 0 loop
               M := M / 2;
               E := E + 1;
            end loop;
            if E >= 0 then
               F := Fit (Big_Of (M) * Two**E, Big_Of (1));
            else
               F := Fit (Big_Of (M), Two**(-E));
            end if;
         end;
      end if;
   exception
      when Overflow =>
         F := Zero;
         Err := No_Value_Error ("exact fraction overflow");
   end From_Float;

   function Image (F : Frac) return String is
      function Trim (S : String) return String
      is (Ada.Strings.Fixed.Trim (S, Ada.Strings.Both));
   begin
      if F.Den = Big_Of (1) then
         return Trim (Big.To_String (F.Num));
      end if;
      return Trim (Big.To_String (F.Num)) & "/" & Trim (Big.To_String (F.Den));
   end Image;

   function To_Float (F : Frac) return Long_Float
   is (Long_Float'Value (Big.To_String (F.Num))
       / Long_Float'Value (Big.To_String (F.Den)));

   function Rows (T : Tableau) return Natural
   is (T.M);
   function Cols (T : Tableau) return Natural
   is (T.Last);
   function Phase (T : Tableau) return Positive
   is (T.Ph);
   function Cell (T : Tableau; I, J : Natural) return Frac
   is (T.Cells (I, J));
   function Basic (T : Tableau; I : Natural) return Natural
   is (T.Bas (I));

   procedure Pivot (T : in out Tableau; R, C : Natural) is
      P : constant Frac := T.Cells (R, C);
   begin
      for J in 0 .. T.Last loop
         if not Is_Zero (T.Cells (R, J)) then
            T.Cells (R, J) := Div (T.Cells (R, J), P);
         end if;
      end loop;
      for I in 0 .. T.M loop
         declare
            F : constant Frac := T.Cells (I, C);
         begin
            if I /= R and then not Is_Zero (F) then
               for J in 0 .. T.Last loop
                  if not Is_Zero (T.Cells (R, J)) then
                     T.Cells (I, J) :=
                       Sub (T.Cells (I, J), Mul (F, T.Cells (R, J)));
                  end if;
               end loop;
            end if;
         end;
      end loop;
      T.Bas (R) := C;
   end Pivot;

   --  Phase 1 costs 1 on the artificial columns; phase 2 is the objective.
   procedure Set_Costs
     (T         : in out Tableau;
      Art0, N   : Natural;
      Maxi      : Boolean;
      C         : Frac_Vector;
      Phase_One : Boolean)
   is
      function Cost (J : Natural) return Frac
      is (if Phase_One
          then (if J >= Art0 then One else Zero)
          elsif J >= N
          then Zero
          elsif Maxi
          then Neg (C (C'First + J))
          else C (C'First + J));
   begin
      for J in 0 .. T.Last - 1 loop
         T.Cells (T.M, J) := Cost (J);
      end loop;
      T.Cells (T.M, T.Last) := Zero;
      for I in 0 .. T.M - 1 loop
         declare
            Cb : constant Frac := Cost (T.Bas (I));
         begin
            if not Is_Zero (Cb) then
               for J in 0 .. T.Last loop
                  T.Cells (T.M, J) :=
                    Sub (T.Cells (T.M, J), Mul (Cb, T.Cells (I, J)));
               end loop;
            end if;
         end;
      end loop;
   end Set_Costs;

   function Entering (T : Tableau; Allowed : Natural) return Integer is
   begin
      for J in 0 .. Allowed - 1 loop
         if Sign (T.Cells (T.M, J)) < 0 then
            return J;
         end if;
      end loop;
      return No_Index;
   end Entering;

   function Leaving (T : Tableau; C : Natural) return Integer is
      Row  : Integer := No_Index;
      Best : Frac;
   begin
      for I in 0 .. T.M - 1 loop
         if Sign (T.Cells (I, C)) > 0 then
            declare
               Ratio : constant Frac :=
                 Div (T.Cells (I, T.Last), T.Cells (I, C));
               Cmp   : constant Integer :=
                 (if Row = No_Index then -1 else Compare (Ratio, Best));
            begin
               if Cmp < 0 or else (Cmp = 0 and then T.Bas (I) < T.Bas (Row))
               then
                  Row := I;
                  Best := Ratio;
               end if;
            end;
         end if;
      end loop;
      return Row;
   end Leaving;

   procedure Notify
     (T : in out Tableau; Ph : Positive; On : Step_Callback; E, L : Integer) is
   begin
      T.Ph := Ph;
      if On /= null then
         On (T, E, L);
      end if;
   end Notify;

   --  True at an optimum, False when the objective is unbounded.
   function Iterate
     (T       : in out Tableau;
      Allowed : Natural;
      Ph      : Positive;
      Pivots  : in out Natural;
      On      : Step_Callback) return Boolean is
   begin
      loop
         declare
            C : constant Integer := Entering (T, Allowed);
            R : Integer;
         begin
            if C = No_Index then
               Notify (T, Ph, On, No_Index, No_Index);
               return True;
            end if;
            R := Leaving (T, C);
            Notify (T, Ph, On, C, R);
            if R = No_Index then
               return False;
            end if;
            if Pivots >= Pivot_Limit then
               raise Overflow;
            end if;
            Pivots := Pivots + 1;
            Pivot (T, R, C);
         end;
      end loop;
   end Iterate;

   type Bool_Array is array (0 .. Max_Dim - 1) of Boolean;
   type Rel_Array is array (0 .. Max_Dim - 1) of Relation;

   type Plan is record
      Flip     : Bool_Array := [others => False];
      Rel      : Rel_Array := [others => Equal];
      Init_Col : Basis_Array := [others => 0];
      Art0     : Natural := 0;
      Cols     : Natural := 0;
   end record;

   function Make_Plan
     (N : Natural; Rels : Relation_Vector; B : Frac_Vector) return Plan
   is
      P      : Plan;
      Ns, Na : Natural := 0;
      Si, Ai : Natural;
   begin
      for I in 0 .. B'Length - 1 loop
         declare
            R    : Relation := Rels (Rels'First + I);
            Flip : constant Boolean := Sign (B (B'First + I)) < 0;
         begin
            if Flip and then R = Less_Equal then
               R := Greater_Equal;
            elsif Flip and then R = Greater_Equal then
               R := Less_Equal;
            end if;
            P.Flip (I) := Flip;
            P.Rel (I) := R;
            Ns := Ns + (if R /= Equal then 1 else 0);
            Na := Na + (if R /= Less_Equal then 1 else 0);
         end;
      end loop;
      P.Art0 := N + Ns;
      P.Cols := P.Art0 + Na;
      Si := N;
      Ai := P.Art0;
      for I in 0 .. B'Length - 1 loop
         case P.Rel (I) is
            when Less_Equal    =>
               P.Init_Col (I) := Si;
               Si := Si + 1;

            when Greater_Equal =>
               P.Init_Col (I) := Ai;
               Si := Si + 1;
               Ai := Ai + 1;

            when Equal         =>
               P.Init_Col (I) := Ai;
               Ai := Ai + 1;
         end case;
      end loop;
      return P;
   end Make_Plan;

   procedure Fill
     (T : in out Tableau; A, B : Frac_Vector; P : Plan; N : Natural)
   is
      Si : Natural := N;
   begin
      for I in 0 .. T.M - 1 loop
         for J in 0 .. N - 1 loop
            declare
               V : constant Frac := A (A'First + I * N + J);
            begin
               T.Cells (I, J) := (if P.Flip (I) then Neg (V) else V);
            end;
         end loop;
         T.Cells (I, P.Cols) :=
           (if P.Flip (I) then Neg (B (B'First + I)) else B (B'First + I));
         declare
            Col : constant Natural := P.Init_Col (I);
         begin
            if P.Rel (I) = Equal then
               T.Cells (I, Col) := One;
            else
               T.Cells (I, Si) := (if Col = Si then One else Neg (One));
               Si := Si + 1;
               if Col /= Si - 1 then
                  T.Cells (I, Col) := One;
               end if;
            end if;
            T.Bas (I) := Col;
         end;
      end loop;
   end Fill;

   function Dot (A : Frac_Vector; X : Result_Array) return Frac is
      S : Frac := Zero;
   begin
      for K in 0 .. A'Length - 1 loop
         if not Is_Zero (A (A'First + K)) and then not Is_Zero (X (K)) then
            S := Add (S, Mul (A (A'First + K), X (K)));
         end if;
      end loop;
      return S;
   end Dot;

   procedure Finish
     (T       : Tableau;
      Kind    : Sense;
      C, A, B : Frac_Vector;
      P       : Plan;
      Pivots  : Natural;
      Res     : in out Lp_Result)
   is
      N         : constant Natural := C'Length;
      M         : constant Natural := B'Length;
      Maxi      : constant Boolean := Kind = Maximize;
      Basic_Col : array (0 .. 3 * Max_Dim) of Boolean := [others => False];
   begin
      Res.Status := Optimal;
      Res.Pivots := Pivots;
      for I in 0 .. M - 1 loop
         Res.Basis (I) := T.Bas (I);
         if T.Bas (I) < N then
            Res.X (T.Bas (I)) := T.Cells (I, T.Last);
         end if;
      end loop;
      Res.Objective := Dot (C, Res.X);
      for I in 0 .. M - 1 loop
         declare
            Row : constant Frac_Vector :=
              A (A'First + I * N .. A'First + I * N + N - 1);
            Y   : constant Frac := Neg (T.Cells (M, P.Init_Col (I)));
         begin
            Res.Slack (I) := Sub (B (B'First + I), Dot (Row, Res.X));
            Res.Dual (I) := (if P.Flip (I) = Maxi then Y else Neg (Y));
         end;
      end loop;
      for J in 0 .. N - 1 loop
         declare
            S : Frac := Zero;
         begin
            for I in 0 .. M - 1 loop
               declare
                  Aij : constant Frac := A (A'First + I * N + J);
               begin
                  if not Is_Zero (Aij) and then not Is_Zero (Res.Dual (I)) then
                     S := Add (S, Mul (Res.Dual (I), Aij));
                  end if;
               end;
            end loop;
            Res.Reduced_Cost (J) := Sub (C (C'First + J), S);
         end;
      end loop;
      for I in 0 .. M - 1 loop
         Basic_Col (Res.Basis (I)) := True;
      end loop;
      for J in 0 .. P.Art0 - 1 loop
         if not Basic_Col (J) and then Is_Zero (T.Cells (M, J)) then
            Res.Alternative_Optima := True;
         end if;
      end loop;
   end Finish;

   function Check_Args
     (C, A : Frac_Vector; Relations : Relation_Vector; B : Frac_Vector)
      return Error
   is
      N : constant Natural := C'Length;
      M : constant Natural := B'Length;
   begin
      if N < 1 or else N > Max_Dim then
         return Invalid_Input_Error ("c", "needs 1 to 64 variables");
      elsif M < 1 or else M > Max_Dim then
         return Invalid_Input_Error ("b", "needs 1 to 64 rows");
      elsif A'Length /= M * N then
         return Length_Mismatch_Error ("a", M * N, A'Length);
      elsif Relations'Length /= M then
         return Length_Mismatch_Error ("relations", M, Relations'Length);
      end if;
      return (Kind => Ok);
   end Check_Args;

   procedure Run
     (Kind      : Sense;
      C, A      : Frac_Vector;
      Relations : Relation_Vector;
      B         : Frac_Vector;
      Result    : in out Lp_Result;
      On        : Step_Callback)
   is
      N      : constant Natural := C'Length;
      M      : constant Natural := B'Length;
      P      : constant Plan := Make_Plan (N, Relations, B);
      T      : Tableau (M, P.Cols);
      Pivots : Natural := 0;
      Maxi   : constant Boolean := Kind = Maximize;
   begin
      Result.N := N;
      Result.M := M;
      Fill (T, A, B, P, N);
      if P.Cols > P.Art0 then
         Set_Costs (T, P.Art0, N, Maxi, C, True);
         if Iterate (T, P.Cols, 1, Pivots, On) then
            null;
         end if;
         if Sign (T.Cells (M, P.Cols)) /= 0 then
            Result.Status := Infeasible;
            Result.Pivots := Pivots;
            return;
         end if;
         for I in 0 .. M - 1 loop
            if T.Bas (I) >= P.Art0 then
               for J in 0 .. P.Art0 - 1 loop
                  if not Is_Zero (T.Cells (I, J)) then
                     Notify (T, 1, On, J, I);
                     Pivots := Pivots + 1;
                     Pivot (T, I, J);
                     exit;
                  end if;
               end loop;
            end if;
         end loop;
      end if;
      Set_Costs (T, P.Art0, N, Maxi, C, False);
      if not Iterate (T, P.Art0, 2, Pivots, On) then
         Result.Status := Unbounded;
         Result.Pivots := Pivots;
         return;
      end if;
      Finish (T, Kind, C, A, B, P, Pivots, Result);
   end Run;

   procedure Solve
     (Kind      : Sense;
      C, A      : Frac_Vector;
      Relations : Relation_Vector;
      B         : Frac_Vector;
      Result    : out Lp_Result;
      Err       : out Error;
      On_Step   : Step_Callback := null) is
   begin
      Result := (Objective => Zero, others => <>);
      Err := Check_Args (C, A, Relations, B);
      if Err.Kind = Ok then
         Run (Kind, C, A, Relations, B, Result, On_Step);
      end if;
   exception
      when Overflow =>
         Result := (Objective => Zero, others => <>);
         Err := No_Value_Error ("exact fraction overflow");
   end Solve;
end Ricemath_Finite_Math.Simplex;
