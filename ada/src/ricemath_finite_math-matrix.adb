package body Ricemath_Finite_Math.Matrix is
   function Finite (X : Real) return Boolean
   is (X >= Real'First and then X <= Real'Last);
   function Arithmetic_Error return Error
   is (No_Value_Error ("the formula gives no finite value for these inputs"));
   procedure Check_Dim (Name : String; D : Natural; E : in out Error) is
   begin
      if E.Kind = Ok and then D = 0 then
         E := Invalid_Input_Error (Name, "must be at least 1");
      end if;
   end Check_Dim;
   --  Length := X * Y, or an error named Name when the product overflows.
   procedure Product_Length
     (Name : String; X, Y : Natural; Length : out Natural; E : in out Error) is
   begin
      Length := 0;
      if E.Kind /= Ok then
         return;
      elsif X > Natural'Last / Y then
         E := Invalid_Input_Error (Name, "dimension product exceeds usize");
      else
         Length := X * Y;
      end if;
   end Product_Length;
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
   --  No checks: the callers have checked dimensions and lengths.
   procedure Product
     (M, K, P : Natural;
      A, B    : Vector;
      Output  : in out Vector;
      Err     : out Error)
   is
      Sum : Real;
   begin
      Err := (Kind => Ok);
      for I in 0 .. M - 1 loop
         for J in 0 .. P - 1 loop
            Sum := 0.0;
            for H in 0 .. K - 1 loop
               Sum := Sum + A (A'First + I * K + H) * B (B'First + H * P + J);
            end loop;
            if not Finite (Sum) then
               Err := Arithmetic_Error;
               return;
            end if;
            Output (Output'First + I * P + J) := Sum;
         end loop;
      end loop;
   end Product;
   procedure Add
     (Rows, Cols : Natural;
      A, B       : Vector;
      Output     : in out Vector;
      Err        : out Error)
   is
      Len : Natural;
      Sum : Real;
   begin
      Err := (Kind => Ok);
      Check_Dim ("rows", Rows, Err);
      Check_Dim ("cols", Cols, Err);
      Product_Length ("rows", Rows, Cols, Len, Err);
      Check_Length ("a", A, Len, Err);
      Check_Length ("b", B, Len, Err);
      Check_Length ("out", Output, Len, Err);
      Check_Values ("a", A, Err);
      Check_Values ("b", B, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      for I in 0 .. Len - 1 loop
         Sum := A (A'First + I) + B (B'First + I);
         if not Finite (Sum) then
            Err := Arithmetic_Error;
            return;
         end if;
         Output (Output'First + I) := Sum;
      end loop;
   end Add;
   procedure Multiply
     (M, K, P : Natural;
      A, B    : Vector;
      Output  : in out Vector;
      Err     : out Error)
   is
      Al, Bl, Ol : Natural;
   begin
      Err := (Kind => Ok);
      Check_Dim ("m", M, Err);
      Check_Dim ("k", K, Err);
      Check_Dim ("p", P, Err);
      Product_Length ("m", M, K, Al, Err);
      Product_Length ("k", K, P, Bl, Err);
      Product_Length ("m", M, P, Ol, Err);
      Check_Length ("a", A, Al, Err);
      Check_Length ("b", B, Bl, Err);
      Check_Length ("out", Output, Ol, Err);
      Check_Values ("a", A, Err);
      Check_Values ("b", B, Err);
      if Err.Kind = Ok then
         Product (M, K, P, A, B, Output, Err);
      end if;
   end Multiply;
   procedure Power
     (N      : Natural;
      A      : Vector;
      E      : Exponent;
      Output : in out Vector;
      Work   : in out Vector;
      Err    : out Error)
   is
      Len, Work_Len : Natural;
      Exp           : Exponent := E;
   begin
      Err := (Kind => Ok);
      Check_Dim ("n", N, Err);
      Product_Length ("n", N, N, Len, Err);
      Product_Length ("n", 2, Len, Work_Len, Err);
      Check_Length ("a", A, Len, Err);
      Check_Length ("out", Output, Len, Err);
      Check_Length ("work", Work, Work_Len, Err);
      Check_Values ("a", A, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      declare
         Base_At   : constant Natural := Work'First;
         Buffer_At : constant Natural := Work'First + Len;
         Base      : Vector renames Work (Base_At .. Base_At + Len - 1);
         Buffer    : Vector renames Work (Buffer_At .. Buffer_At + Len - 1);
      begin
         Output := [others => 0.0];
         for I in 0 .. N - 1 loop
            Output (Output'First + I * N + I) := 1.0;
         end loop;
         Base := A;
         while Exp /= 0 loop
            if (Exp and 1) /= 0 then
               Product (N, N, N, Output, Base, Buffer, Err);
               if Err.Kind /= Ok then
                  return;
               end if;
               Output := Buffer;
            end if;
            Exp := Exp / 2;
            if Exp /= 0 then
               Product (N, N, N, Base, Base, Buffer, Err);
               if Err.Kind /= Ok then
                  return;
               end if;
               Base := Buffer;
            end if;
         end loop;
      end;
   end Power;
end Ricemath_Finite_Math.Matrix;
