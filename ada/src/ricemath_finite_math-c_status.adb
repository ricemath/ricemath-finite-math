package body Ricemath_Finite_Math.C_Status is
   use type Interfaces.Integer_32;

   function Status_Name (Status : Interfaces.Integer_32) return String is
   begin
      case Status is
         when 0      =>
            return "ok";

         when 1      =>
            return "invalid_input";

         when 2      =>
            return "length_mismatch";

         when 3      =>
            return "singular";

         when 4      =>
            return "no_value";

         when 5      =>
            return "no_solution";

         when 6      =>
            return "null_pointer";

         when 7      =>
            return "panic";

         when 8      =>
            return "unknown_error";

         when others =>
            return "unknown";
      end case;
   end Status_Name;

   function Error_Kind_Name (Code : Interfaces.Integer_32) return String is
   begin
      return Status_Name (Code mod 256);
   end Error_Kind_Name;
end Ricemath_Finite_Math.C_Status;
