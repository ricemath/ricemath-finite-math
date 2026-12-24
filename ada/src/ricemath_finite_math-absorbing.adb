package body Ricemath_Finite_Math.Absorbing is
   function Finite (X : Real) return Boolean
   is (X >= Real'First and then X <= Real'Last);
   function Arithmetic_Error return Error
   is (No_Value_Error ("the formula gives no finite value for these inputs"));
   function Size_Error (Name : String) return Error
   is (Invalid_Input_Error (Name, "matrix or workspace size overflows usize"));
   function Dimensions (T, Factor, Extra : Natural) return Error
   is (if T = 0
       then Invalid_Input_Error ("t", "must be at least 1")
       elsif T > Natural'Last / T
         or else T * T > (Natural'Last - Extra) / Factor
       then Size_Error ("t")
       else (Kind => Ok));
   procedure Check_Length
     (Name : String; V : Vector; N : Natural; E : in out Error) is
   begin
      if E.Kind = Ok and then V'Length /= N then
         E := Length_Mismatch_Error (Name, N, V'Length);
      end if;
   end Check_Length;
   procedure Check_Values (Name : String; V : Vector; E : in out Error) is
   begin
      if E.Kind = Ok and then (for some X of V => not Finite (X)) then
         E := Invalid_Input_Error (Name, "must hold only finite values");
      end if;
   end Check_Values;
   --  The augmented rows keep matrix and right-hand-side operations together.
   --  Partial pivoting and arithmetic follow src/linsys.rs.
   procedure Reduce (N, Cols : Positive; M : in out Vector; E : out Error) is
      Width                           : constant Positive := N + Cols;
      function Index (I, J : Natural) return Natural
      is (M'First + I * Width + J);
      Max, Threshold, P, Factor, Temp : Real := 0.0;
      Pivot                           : Natural;
   begin
      E := (Kind => Ok);
      for I in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            Max := Real'Max (Max, abs M (Index (I, J)));
         end loop;
      end loop;
      Threshold := (Real (Long_Float (N)) * Real'Model_Epsilon) * Max;
      for K in 0 .. N - 1 loop
         Pivot := K;
         for I in K + 1 .. N - 1 loop
            if abs M (Index (I, K)) > abs M (Index (Pivot, K)) then
               Pivot := I;
            end if;
         end loop;
         P := M (Index (Pivot, K));
         if abs P <= Threshold then
            E := Singular_Error;
            return;
         end if;
         if Pivot /= K then
            for J in 0 .. Width - 1 loop
               Temp := M (Index (K, J));
               M (Index (K, J)) := M (Index (Pivot, J));
               M (Index (Pivot, J)) := Temp;
            end loop;
         end if;
         for I in K + 1 .. N - 1 loop
            Factor := M (Index (I, K)) / P;
            M (Index (I, K)) := 0.0;
            for J in K + 1 .. Width - 1 loop
               Temp := M (Index (I, J)) - Factor * M (Index (K, J));
               if not Finite (Temp) then
                  E := Arithmetic_Error;
                  return;
               end if;
               M (Index (I, J)) := Temp;
            end loop;
         end loop;
      end loop;
      for I in reverse 0 .. N - 1 loop
         for J in N .. Width - 1 loop
            Temp := M (Index (I, J));
            for K in I + 1 .. N - 1 loop
               Temp := Temp - M (Index (I, K)) * M (Index (K, J));
            end loop;
            Temp := Temp / M (Index (I, I));
            if not Finite (Temp) then
               E := Arithmetic_Error;
               return;
            end if;
            M (Index (I, J)) := Temp;
         end loop;
      end loop;
   end Reduce;
   procedure Compute
     (T            : Natural;
      Q            : Vector;
      Output, Work : in out Vector;
      Steps        : Boolean;
      Err          : out Error)
   is
      Cols  : constant Natural := (if Steps then 1 else T);
      Width : constant Natural :=
        (if T <= Natural'Last / 2 then T + Cols else 0);
   begin
      Err := Dimensions (T, 2, (if Steps then T else 0));
      if Err.Kind /= Ok then
         return;
      end if;
      Check_Length ("q", Q, T * T, Err);
      Check_Length ("out", Output, T * Cols, Err);
      Check_Length ("work", Work, 2 * T * T + (if Steps then T else 0), Err);
      Check_Values ("q", Q, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      for I in 0 .. T - 1 loop
         for J in 0 .. Width - 1 loop
            Work (Work'First + I * Width + J) :=
              (if J < T
               then (if I = J then 1.0 else 0.0) - Q (Q'First + I * T + J)
               elsif Steps or else J - T = I
               then 1.0
               else 0.0);
         end loop;
      end loop;
      Reduce (T, Cols, Work, Err);
      if Err.Kind = Ok then
         for I in 0 .. T - 1 loop
            Output
              (Output'First + I * Cols .. Output'First + (I + 1) * Cols - 1) :=
              Work
                (Work'First
                 + I * Width
                 + T
                 .. Work'First + (I + 1) * Width - 1);
         end loop;
      end if;
   end Compute;
   procedure Fundamental_Matrix
     (T : Natural; Q : Vector; Output, Work : in out Vector; Err : out Error)
   is
   begin
      Compute (T, Q, Output, Work, False, Err);
   end Fundamental_Matrix;
   procedure Expected_Steps
     (T : Natural; Q : Vector; Output, Work : in out Vector; Err : out Error)
   is
   begin
      Compute (T, Q, Output, Work, True, Err);
   end Expected_Steps;
   procedure Absorption_Probabilities
     (T, A         : Natural;
      Q, R         : Vector;
      Output, Work : in out Vector;
      Err          : out Error)
   is
      Sum : Real;
   begin
      Err :=
        (if T = 0
         then Invalid_Input_Error ("t", "must be at least 1")
         elsif A = 0
         then Invalid_Input_Error ("a", "must be at least 1")
         else Dimensions (T, 3, 0));
      if Err.Kind /= Ok then
         return;
      elsif A > Natural'Last / T then
         Err := Size_Error ("a");
         return;
      end if;
      Check_Length ("q", Q, T * T, Err);
      Check_Length ("r", R, T * A, Err);
      Check_Length ("out", Output, T * A, Err);
      Check_Length ("work", Work, 3 * T * T, Err);
      Check_Values ("q", Q, Err);
      Check_Values ("r", R, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      declare
         Inv : Vector renames Work (Work'First .. Work'First + T * T - 1);
      begin
         Fundamental_Matrix
           (T, Q, Inv, Work (Work'First + T * T .. Work'Last), Err);
         if Err.Kind /= Ok then
            return;
         end if;
         for I in 0 .. T - 1 loop
            for J in 0 .. A - 1 loop
               Sum := 0.0;
               for K in 0 .. T - 1 loop
                  Sum :=
                    Sum
                    + Inv (Inv'First + I * T + K) * R (R'First + K * A + J);
               end loop;
               if not Finite (Sum) then
                  Err := Arithmetic_Error;
                  return;
               end if;
               Output (Output'First + I * A + J) := Sum;
            end loop;
         end loop;
      end;
   end Absorption_Probabilities;
end Ricemath_Finite_Math.Absorbing;
