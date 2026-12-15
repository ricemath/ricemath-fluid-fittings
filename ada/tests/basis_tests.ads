with AUnit.Test_Suites;

package Basis_Tests
  with SPARK_Mode => Off
is
   --  Tests use host floating-point arithmetic and fixture I/O.
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
end Basis_Tests;
