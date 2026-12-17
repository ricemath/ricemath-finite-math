generic
   type Real is digits <>;
package Ricemath_Finite_Math.Absorbing with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   type Vector is array (Natural range <>) of Real;
   --  N=(I-Q)**(-1), expected visits (dimensionless). Row-major q and output
   --  have t*t entries, work has 2*t*t. Initial buffers are ignored.
   --  Invalid_Input: dimension, overflow, nonfinite q. Length_Mismatch:
   --  buffers. Singular: small pivot. No_Value: nonfinite arithmetic.
   procedure Fundamental_Matrix
     (T : Natural; Q : Vector; Output, Work : in out Vector; Err : out Error);
   --  Solve (I-Q)*output=1, in steps. q has t*t entries, output t,
   --  work 2*t*t+t. Same errors as Fundamental_Matrix.
   procedure Expected_Steps
     (T : Natural; Q : Vector; Output, Work : in out Vector; Err : out Error);
   --  B=N*R, dimensionless probabilities. q has t*t entries, r and output
   --  t*a, work 3*t*t. Same errors; dimensions t,a must be positive.
   --  Caller supplies valid transient blocks and disjoint buffers.
   procedure Absorption_Probabilities
     (T, A         : Natural;
      Q, R         : Vector;
      Output, Work : in out Vector;
      Err          : out Error);
end Ricemath_Finite_Math.Absorbing;
