package body Ricemath_Finite_Math.Linsys is
   function Finite (X : Real) return Boolean
   is (X >= Real'First and then X <= Real'Last);
   function Arithmetic_Error return Error
   is (No_Value_Error ("the formula gives no finite value for these inputs"));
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
   procedure Clear_Below
     (N, Cols, K : Natural; A, Rhs : in out Vector; P : Real; E : out Error)
   is
      Factor, Next : Real;
   begin
      E := (Kind => Ok);
      for I in K + 1 .. N - 1 loop
         Factor := A (A'First + I * N + K) / P;
         A (A'First + I * N + K) := 0.0;
         for J in K + 1 .. N - 1 loop
            Next := A (A'First + I * N + J) - Factor * A (A'First + K * N + J);
            if not Finite (Next) then
               E := Arithmetic_Error;
               return;
            end if;
            A (A'First + I * N + J) := Next;
         end loop;
         for J in 1 .. Cols loop
            Next :=
              Rhs (Rhs'First + I * Cols + J - 1)
              - Factor * Rhs (Rhs'First + K * Cols + J - 1);
            if not Finite (Next) then
               E := Arithmetic_Error;
               return;
            end if;
            Rhs (Rhs'First + I * Cols + J - 1) := Next;
         end loop;
      end loop;
   end Clear_Below;
   procedure Eliminate
     (N, Cols : Natural;
      A, Rhs  : in out Vector;
      Check   : Boolean;
      Det     : out Real;
      E       : out Error)
   is
      Max, Threshold, P, Temp : Real := 0.0;
      Pivot                   : Natural;
   begin
      E := (Kind => Ok);
      Det := 1.0;
      for X of A loop
         Max := Real'Max (Max, abs X);
      end loop;
      Threshold := (Real (Long_Float (N)) * Real'Model_Epsilon) * Max;
      for K in 0 .. N - 1 loop
         Pivot := K;
         for I in K + 1 .. N - 1 loop
            if abs A (A'First + I * N + K) > abs A (A'First + Pivot * N + K)
            then
               Pivot := I;
            end if;
         end loop;
         P := A (A'First + Pivot * N + K);
         if Check and then abs P <= Threshold then
            E := Singular_Error;
            return;
         end if;
         if P = 0.0 then
            Det := 0.0;
            return;
         end if;
         if Pivot /= K then
            for J in 0 .. N - 1 loop
               Temp := A (A'First + K * N + J);
               A (A'First + K * N + J) := A (A'First + Pivot * N + J);
               A (A'First + Pivot * N + J) := Temp;
            end loop;
            for J in 1 .. Cols loop
               Temp := Rhs (Rhs'First + K * Cols + J - 1);
               Rhs (Rhs'First + K * Cols + J - 1) :=
                 Rhs (Rhs'First + Pivot * Cols + J - 1);
               Rhs (Rhs'First + Pivot * Cols + J - 1) := Temp;
            end loop;
            Det := -Det;
         end if;
         if not Check then
            Det := Det * P;
         end if;
         Clear_Below (N, Cols, K, A, Rhs, P, E);
         if E.Kind /= Ok then
            return;
         end if;
      end loop;
   end Eliminate;
   procedure Back_Substitute
     (N, Cols : Natural; A : Vector; Rhs : in out Vector; E : out Error)
   is
      V : Real;
   begin
      E := (Kind => Ok);
      for I in reverse 0 .. N - 1 loop
         for J in 1 .. Cols loop
            V := Rhs (Rhs'First + I * Cols + J - 1);
            for K in I + 1 .. N - 1 loop
               V :=
                 V
                 - A (A'First + I * N + K)
                   * Rhs (Rhs'First + K * Cols + J - 1);
            end loop;
            V := V / A (A'First + I * N + I);
            if not Finite (V) then
               E := Arithmetic_Error;
               return;
            end if;
            Rhs (Rhs'First + I * Cols + J - 1) := V;
         end loop;
      end loop;
   end Back_Substitute;
   type Operation is (Determinant_Op, Solve_Op, Inverse_Op);
   procedure Compute
     (Op           : Operation;
      N            : Natural;
      A, B         : Vector;
      Output, Work : in out Vector;
      Det          : out Real;
      E            : out Error)
   is
      Size, Cols : Natural;
   begin
      Det := 0.0;
      E := (Kind => Ok);
      if N = 0 then
         E := Invalid_Input_Error ("n", "must be at least 1");
         return;
      elsif N > Natural'Last / N then
         E := Invalid_Input_Error ("n", "matrix size overflows usize");
         return;
      end if;
      Size := N * N;
      Check_Length ("a", A, Size, E);
      if Op = Inverse_Op then
         Check_Length ("out", Output, Size, E);
      end if;
      Check_Length ("work", Work, Size, E);
      if Op = Solve_Op then
         Check_Length ("b", B, N, E);
         Check_Length ("x", Output, N, E);
      end if;
      Check_Values ("a", A, E);
      if Op = Solve_Op then
         Check_Values ("b", B, E);
      end if;
      if E.Kind /= Ok then
         return;
      end if;
      Work := A;
      Cols :=
        (case Op is
           when Determinant_Op => 0,
           when Solve_Op       => 1,
           when Inverse_Op     => N);
      if Op = Solve_Op then
         Output := B;
      elsif Op = Inverse_Op then
         Output := [others => 0.0];
         for I in 0 .. N - 1 loop
            Output (Output'First + I * N + I) := 1.0;
         end loop;
      end if;
      Eliminate (N, Cols, Work, Output, Op /= Determinant_Op, Det, E);
      if E.Kind /= Ok then
         return;
      end if;
      if Op = Determinant_Op then
         if not Finite (Det) then
            E := Arithmetic_Error;
         end if;
      else
         Back_Substitute (N, Cols, Work, Output, E);
      end if;
   end Compute;
   procedure Determinant
     (N     : Natural;
      A     : Vector;
      Work  : in out Vector;
      Value : out Real;
      Err   : out Error)
   is
      Empty : Vector (1 .. 0);
   begin
      Compute (Determinant_Op, N, A, [], Empty, Work, Value, Err);
   end Determinant;
   procedure Solve
     (N : Natural; A, B : Vector; X, Work : in out Vector; Err : out Error)
   is
      Det : Real;
   begin
      Compute (Solve_Op, N, A, B, X, Work, Det, Err);
   end Solve;
   procedure Inverse
     (N : Natural; A : Vector; Output, Work : in out Vector; Err : out Error)
   is
      Det   : Real;
      Empty : Vector (1 .. 0);
   begin
      Compute (Inverse_Op, N, A, Empty, Output, Work, Det, Err);
   end Inverse;
end Ricemath_Finite_Math.Linsys;
