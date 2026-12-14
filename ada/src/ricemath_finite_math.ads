--  Finite math for money. Errors are values, not exceptions.
package Ricemath_Finite_Math
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.1";

   Batch_Chunk : constant := 64;
   --  Maximum number of lanes in a stack-resident kernel chunk.

   type When_Kind is (End_Of_Period, Begin_Of_Period);
   --  When a payment is made in its period.

   Max_Text : constant := 64;

   subtype Text_Length is Natural range 0 .. Max_Text;

   type Text (Length : Text_Length := 0) is record
      Data : String (1 .. Length);
   end record;
   --  A short fixed text for an input name or a reason.

   function To_Text (S : String) return Text
   with Pre => S'Length <= Max_Text;

   type Error_Kind is
     (Ok, Invalid_Input, Length_Mismatch, Singular, No_Value, No_Solution);

   type Error (Kind : Error_Kind := Ok) is record
      case Kind is
         when Ok | Singular =>
            null;

         when Invalid_Input =>
            Name   : Text;
            Reason : Text;

         when Length_Mismatch =>
            Slice    : Text;
            Expected : Natural;
            Found    : Natural;

         when No_Value | No_Solution =>
            Why : Text;
      end case;
   end record;

   function Invalid_Input_Error (Name, Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;

   function Length_Mismatch_Error
     (Name : String; Expected, Found : Natural) return Error
   with Pre => Name'Length <= Max_Text;

   function No_Value_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   function No_Solution_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   function Singular_Error return Error;

   function Message (E : Error) return String;
   --  The text of the Rust Display of the error. Ok gives "ok".

   type Batch_Error_Kind is (Batch_Ok, Batch_Length_Mismatch);

   type Batch_Error (Kind : Batch_Error_Kind := Batch_Ok) is record
      case Kind is
         when Batch_Ok =>
            null;

         when Batch_Length_Mismatch =>
            Slice    : Text;
            Expected : Natural;
            Found    : Natural;
      end case;
   end record;

   function Message (E : Batch_Error) return String;

   --  The public structs of the crate, generic over the float type.
   generic
      type Real is digits <>;
   package Types
     with SPARK_Mode => Off  --  Float arithmetic units are outside SPARK.
   is

      type Period is record
         Number    : Positive := 1;
         Payment   : Real := 0.0;
         Interest  : Real := 0.0;
         Principal : Real := 0.0;
         Balance   : Real := 0.0;
      end record;
      --  One payment of an amortizing loan, textbook sign convention.

      function Factor (W : When_Kind) return Real
      is (case W is when End_Of_Period => 0.0, when Begin_Of_Period => 1.0);
      --  0 for End_Of_Period, 1 for Begin_Of_Period.

   end Types;

end Ricemath_Finite_Math;
