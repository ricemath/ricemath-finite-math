with Ricemath_Finite_Math.Numeric;

generic
   type Real is digits <>;
package Ricemath_Finite_Math.Measured with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   package Numbers is new Ricemath_Finite_Math.Numeric (Real);
   --  A measured value: Value with a standard deviation (zero is exact).
   type Measured is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
   end record;
   Max_Inputs        : constant := 8;
   type Measured_Array is array (Positive range <>) of Measured;
   type Real_Array is array (Positive range <>) of Real;
   type Gradient_Array is array (1 .. Max_Inputs) of Real;
   --  Optional correlations, row-major; the empty default is the identity.
   type Correlation is array (Positive range <>, Positive range <>) of Real;
   No_Correlation    : constant Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => 0.0]];
   type Note_Kind is (No_Note, Near_Limit, Unavailable);
   type Note_Type is record
      Kind   : Note_Kind := No_Note;
      Input  : Text;
      Reason : Text;
   end record;
   --  Text of a note: empty for No_Note.
   function Image (N : Note_Type) return String;
   Unavailable_Value : exception;
   --  Result of a measured call. Err is the plain error (or std_dev).
   --  Read through Value and Std_Dev; Grad holds Count partial derivatives.
   type Measured_Result is record
      Val   : Real := 0.0;
      Dev   : Real := 0.0;
      Grad  : Gradient_Array := [others => 0.0];
      Count : Natural := 0;
      Note  : Note_Type;
      Err   : Error;
   end record;
   --  Both raise Unavailable_Value when the output is unavailable.
   function Value (R : Measured_Result) return Real;
   function Std_Dev (R : Measured_Result) return Real;
   --  Names: input names separated by commas, in plain argument order.
   --  Lo, Hi: input limits (use -Real'Last and Real'Last for none).
   --  Plain: the plain result; Grad: its partial derivatives (when Ok).
   function Propagate
     (Names     : String;
      X         : Measured_Array;
      Lo        : Real_Array;
      Hi        : Real_Array;
      Plain     : Real;
      Plain_Err : Error;
      Grad      : Real_Array;
      Corr      : Correlation := No_Correlation) return Measured_Result;
end Ricemath_Finite_Math.Measured;
