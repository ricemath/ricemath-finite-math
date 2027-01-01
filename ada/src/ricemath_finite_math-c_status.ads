with Interfaces;

package Ricemath_Finite_Math.C_Status
  with SPARK_Mode => Off
is
   --  Names of C status integers, including unknown and encoded arguments.
   function Status_Name (Status : Interfaces.Integer_32) return String;
   function Error_Kind_Name (Code : Interfaces.Integer_32) return String;
end Ricemath_Finite_Math.C_Status;
