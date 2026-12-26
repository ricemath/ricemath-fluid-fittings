program quickstart
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_fluidfittings
  implicit none
  real(c_double) :: k
  integer(c_int32_t) :: status

  ! Move a loss coefficient (K) of 0.5 from a 0.05 m pipe to a 0.1 m pipe.
  call change_k_basis(0.5_c_double, 0.05_c_double, 0.1_c_double, k, status)
  if (status /= 0) stop 1
  print '(a,f8.4)', 'change_k_basis(0.5, 0.05, 0.1) = ', k

  ! A Cv value must be a finite number that is not negative.
  call cv_to_k(-1.0_c_double, 0.05_c_double, k, status)
  print '(a,i0)', 'status = ', status
  print '(2a)', 'kind = ', error_kind_name(status)
  print '(a,i0)', 'input position = ', error_position(status)
end program quickstart
