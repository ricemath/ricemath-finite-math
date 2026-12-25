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
   --  Value and slopes of the stable sums used by the gradients:
   --  Ordinary: A = (1-(1+R)**(-N))/R; Accumulation: B = ((1+R)**N-1)/R.
   --  The limit at R = 0 is used there. D_Rate and D_Nper are dA/dR, dA/dN.
   type Series is record
      Sum    : Real;
      D_Rate : Real;
      D_Nper : Real;
   end record;
   function Ordinary (R, N : Real) return Series;
   function Accumulation (R, N : Real) return Series;
   --  Standard deviation of the linear form G.X for the standard deviations
   --  U and the correlations Corr (identity when empty).
   function Lin_Sd
     (G, U : Real_Array; Corr : Correlation := No_Correlation) return Real;
   type Boolean_Array is array (Positive range <>) of Boolean;
   No_Strict         : constant Boolean_Array (1 .. 0) := [];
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
      Corr      : Correlation := No_Correlation;
      Strict    : Boolean_Array := No_Strict;
      Corner    : String := "") return Measured_Result;
   --  Strict (I) true: a limit that the input may not reach (2 sigma range
   --  on the limit warns). Corner: an input name that gets the near_limit
   --  note when no limit does (an edge inside the range). A non-finite
   --  gradient of an input with a standard deviation above 0 gives the
   --  Unavailable note.
end Ricemath_Finite_Math.Measured;
