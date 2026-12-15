generic
   type Real is digits <>;
package Ricemath_Finite_Math.Linsys with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   type Vector is array (Natural range <>) of Real;
   --  det(A) is the signed pivot product, in units of A**n.
   --  n>=1; a/work have n*n entries. Exact zero pivots give zero.
   --  Invalid_Input: dimension or nonfinite a; Length_Mismatch: buffers;
   --  No_Value: nonfinite arithmetic. Scratch initial values are ignored.
   procedure Determinant
     (N     : Natural;
      A     : Vector;
      Work  : in out Vector;
      Value : out Real;
      Err   : out Error);
   --  Solve A*x=b. x has b/A units. a/work have n*n entries, b/x n.
   --  Same errors; Singular for |pivot| <= n*epsilon*max(abs(a)).
   --  All lengths are checked before finite inputs a,b. Buffers are disjoint.
   procedure Solve
     (N : Natural; A, B : Vector; X, Work : in out Vector; Err : out Error);
   --  Output=A**(-1), in reciprocal A units. All buffers have n*n entries.
   --  Same errors as Solve. Output and scratch initial values are ignored.
   --  Arithmetic and singular errors can leave partially written buffers.
   procedure Inverse
     (N : Natural; A : Vector; Output, Work : in out Vector; Err : out Error);
end Ricemath_Finite_Math.Linsys;
