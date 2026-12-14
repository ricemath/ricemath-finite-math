package body Ricemath_Finite_Math
  with SPARK_Mode => On
is

   function To_Text (S : String) return Text is
      Result : Text (S'Length);
   begin
      Result.Data := S;
      return Result;
   end To_Text;

   function Invalid_Input_Error (Name, Reason : String) return Error is
   begin
      return
        (Kind   => Invalid_Input,
         Name   => To_Text (Name),
         Reason => To_Text (Reason));
   end Invalid_Input_Error;

   function Length_Mismatch_Error
     (Name : String; Expected, Found : Natural) return Error is
   begin
      return
        (Kind     => Length_Mismatch,
         Slice    => To_Text (Name),
         Expected => Expected,
         Found    => Found);
   end Length_Mismatch_Error;

   function No_Value_Error (Reason : String) return Error is
   begin
      return (Kind => No_Value, Why => To_Text (Reason));
   end No_Value_Error;

   function No_Solution_Error (Reason : String) return Error is
   begin
      return (Kind => No_Solution, Why => To_Text (Reason));
   end No_Solution_Error;

   function Singular_Error return Error
   is (Kind => Singular);

   function Image (N : Natural) return String
   with Post => Image'Result'Length <= Natural'Width;

   function Image (N : Natural) return String is
      Buffer : String (1 .. Natural'Width - 1) := (others => '0');
      Rest   : Natural := N;
   begin
      for Index in reverse Buffer'Range loop
         Buffer (Index) := Character'Val (48 + Rest mod 10);
         Rest := Rest / 10;
         if Rest = 0 then
            return Buffer (Index .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Image;

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Ok              =>
            return "ok";

         when Invalid_Input   =>
            return "invalid input " & E.Name.Data & ": " & E.Reason.Data;

         when Length_Mismatch =>
            return
              "slice "
              & E.Slice.Data
              & " has length "
              & Image (E.Found)
              & ", the dimensions need "
              & Image (E.Expected);

         when Singular        =>
            return "the matrix is singular";

         when No_Value        =>
            return "no value: " & E.Why.Data;

         when No_Solution     =>
            return "no solution: " & E.Why.Data;
      end case;
   end Message;

   function Message (E : Batch_Error) return String is
   begin
      case E.Kind is
         when Batch_Ok              =>
            return "ok";

         when Batch_Length_Mismatch =>
            return
              "slice "
              & E.Slice.Data
              & " has length "
              & Image (E.Found)
              & ", expected "
              & Image (E.Expected);
      end case;
   end Message;

end Ricemath_Finite_Math;
