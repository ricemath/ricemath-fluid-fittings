! Checks of the measured calls: the reference rows, covariance, diagnostics, corners and jumps.
! Run from the fortran/ folder: fpm test.
program check_uncertain
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_is_nan, ieee_value, ieee_positive_inf, ieee_quiet_nan
  use ricemath_fluidfittings
  use replay_dispatch
  use uncertain_dispatch
  implicit none
  integer :: failures
  failures = 0
  call check_reference('../tests/data/uncertain_reference.tsv', failures)
  call check_covariance(failures)
  call check_diagnostics(failures)
  call check_seams(failures)
  call check_plain(failures)
  if (failures /= 0) then
    print '(a,i0,a)', 'FAILED: ', failures, ' checks'
    error stop 1
  end if
  print '(a)', 'all checks passed'

contains

  subroutine expect(ok, what, failures)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    integer, intent(inout) :: failures
    if (.not. ok) then
      print '(2a)', 'FAIL: ', what
      failures = failures + 1
    end if
  end subroutine expect

  logical function near(got, want)
    real(c_double), intent(in) :: got, want
    near = abs(got - want) <= 1.0e-9_c_double * abs(want)
  end function near

  subroutine check_reference(path, failures)
    character(len=*), intent(in) :: path
    integer, intent(inout) :: failures
    character(len=2048) :: line
    character(len=40) :: name
    real(c_double) :: cells(40), x(7), u(7), a(7), plain, nan
    type(measured_out) :: out
    integer(c_int32_t) :: status
    integer :: unit, ios, rows, n, k, tab, p, q
    logical :: known, ok

    rows = 0
    open (newunit=unit, file=path, status='old', action='read', iostat=ios)
    call expect(ios == 0, 'the reference file opens', failures)
    if (ios /= 0) return
    nan = ieee_value(nan, ieee_quiet_nan)
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      tab = index(line, char(9))
      name = line(1:tab - 1)
      p = tab + 1
      n = 0
      do while (p <= len_trim(line))
        q = index(line(p:), char(9))
        n = n + 1
        if (q == 0) then
          read (line(p:len_trim(line)), *) cells(n)
          p = len_trim(line) + 1
        else
          read (line(p:p + q - 2), *) cells(n)
          p = p + q
        end if
      end do
      k = (n - 1) / 2
      x = 0
      a = 0
      do q = 1, k
        x(q) = cells(2 * q)
      end do
      a = x
      u = 0
      call call_measured(trim(name), x(1:k), u(1:k), out=out, status=status, known=known)
      call expect(known .and. status == 0 .and. out%note == 0, trim(name) // ': measured call succeeds', failures)
      ok = near(out%value, cells(1))
      call expect(ok, trim(name) // ': value agrees with the reference', failures)
      call expect(out%std_dev == 0.0_c_double, trim(name) // ': exact inputs give zero std_dev', failures)
      ok = .true.
      do q = 1, k
        if (cells(2 * q + 1) == 0.0_c_double) then
          ok = ok .and. abs(out%gradient(q)) < 1.0e-12_c_double
        else
          ok = ok .and. near(out%gradient(q), cells(2 * q + 1))
        end if
      end do
      call expect(ok, trim(name) // ': gradient agrees with the reference', failures)
      call call_f64(trim(name), a, plain, status, known)
      call expect(status == 0 .and. transfer(plain, 0_c_int64_t) == transfer(out%value, 0_c_int64_t), &
                  trim(name) // ': nominal value is bit-identical to the plain result', failures)
      if (status /= 0 .or. plain /= out%value) print '(a,i0,2es26.17)', trim(name), status, plain, out%value
      rows = rows + 1
    end do
    close (unit)
    call expect(rows >= 50, 'enough reference rows', failures)
  end subroutine check_reference

  subroutine check_covariance(failures)
    integer, intent(inout) :: failures
    type(measured_out) :: out, ident, omitted, exact
    real(c_double) :: corr(2, 2), var, g(2), u(2)
    integer(c_int32_t) :: status
    integer :: i, j

    u = [1.0e-3_c_double, 2.0e-3_c_double]
    corr = reshape([1.0_c_double, 0.5_c_double, 0.5_c_double, 1.0_c_double], [2, 2])
    call contraction_sudden(measured(0.1_c_double, u(1)), measured(0.05_c_double, u(2)), out, status, corr)
    call expect(status == 0, 'correlated call succeeds', failures)
    g = out%gradient
    var = 0
    do i = 1, 2
      do j = 1, 2
        var = var + g(i) * g(j) * u(i) * u(j) * corr(i, j)
      end do
    end do
    call expect(near(out%std_dev, sqrt(var)), 'variance follows the covariance sum', failures)
    corr = reshape([1.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double], [2, 2])
    call contraction_sudden(measured(0.1_c_double, u(1)), measured(0.05_c_double, u(2)), ident, status, corr)
    call contraction_sudden(measured(0.1_c_double, u(1)), measured(0.05_c_double, u(2)), omitted, status)
    call expect(ident%std_dev == omitted%std_dev .and. omitted%std_dev > 0, 'omitted correlation is the identity', failures)
    corr = reshape([1.0_c_double, 1.0_c_double, 1.0_c_double, 1.0_c_double], [2, 2])
    call contraction_sudden(measured(0.1_c_double, u(1)), measured(0.05_c_double, 0.0_c_double), out, status, corr)
    call contraction_sudden(measured(0.1_c_double, u(1)), measured(0.05_c_double), omitted, status)
    call expect(near(out%std_dev, abs(out%gradient(1)) * u(1)), 'an exact input adds no variance', failures)
    call contraction_sudden(measured(0.1_c_double), measured(0.05_c_double), exact, status)
    call expect(status == 0 .and. exact%std_dev == 0.0_c_double .and. exact%gradient(1) /= 0.0_c_double, &
                'entirely exact inputs give zero std_dev and keep the gradient', failures)
    call contraction_sudden(measured(0.1_c_double, u(1)), measured(0.05_c_double, u(2)), out, status, &
                            reshape([1.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double, &
                                     0.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double], [3, 3]))
    call expect(status /= 0 .and. trim(out%field) == 'corr', 'a matrix of the wrong size is rejected', failures)
  end subroutine check_covariance

  subroutine check_diagnostics(failures)
    integer, intent(inout) :: failures
    type(measured_out) :: out
    integer(c_int32_t) :: status
    real(c_double) :: inf, nan
    real(c_double), parameter :: d1 = 0.1_c_double, d2 = 0.05_c_double

    inf = ieee_value(inf, ieee_positive_inf)
    nan = ieee_value(nan, ieee_quiet_nan)
    call contraction_sudden(measured(d1, -1.0e-3_c_double), measured(d2, 0.0_c_double), out, status)
    call expect(status /= 0 .and. trim(out%field) == 'std_dev' .and. ieee_is_nan(out%value), &
                'negative std_dev is named', failures)
    call contraction_sudden(measured(d1, 0.0_c_double), measured(d2, inf), out, status)
    call expect(status /= 0 .and. trim(out%field) == 'std_dev', 'infinite std_dev is named', failures)
    call contraction_sudden(measured(d1, nan), measured(d2, 0.0_c_double), out, status)
    call expect(status /= 0 .and. trim(out%field) == 'std_dev', 'NaN std_dev is named', failures)
    call contraction_sudden(measured(nan, 0.0_c_double), measured(d2, 0.0_c_double), out, status)
    call expect(status /= 0 .and. error_kind(status) == RM_INVALID_INPUT .and. trim(out%field) /= 'std_dev', &
                'invalid nominal input keeps the plain reason', failures)
    call contraction_sudden(measured(d1, 0.0_c_double), measured(0.099_c_double, 1.0e-3_c_double), out, status)
    call expect(status == 0 .and. .not. ieee_is_nan(out%value) .and. note_kind(out%note) == RM_NOTE_NEAR_LIMIT &
                .and. note_position(out%note) == 1, 'a range edge within two std_dev is a near_limit note', failures)
    call expect(index(note_text(out), 'near_limit') > 0 .and. index(note_text(out), 'd2') > 0, &
                'the note text names near_limit and the input', failures)
    call expect(index(note_text(0_c_int32_t), 'no issue') > 0, 'note text of 0', failures)
  end subroutine check_diagnostics

  subroutine check_seams(failures)
    integer, intent(inout) :: failures
    type(measured_out) :: out
    integer(c_int32_t) :: status

    ! The jump at 20 degrees is larger than 0.01 u, so the only output is unavailable: an error.
    call diffuser_conical(measured(0.04_c_double), measured(0.1_c_double), measured(20.0_c_double, 0.5_c_double), &
                          measured(0.02_c_double), out, status)
    call expect(status /= 0 .and. ieee_is_nan(out%value) .and. ieee_is_nan(out%std_dev), &
                'a jump with no available output is an error', failures)
    ! A removable seam (equal pressures) is a near_limit note with a usable std_dev.
    call nozzle_expansibility(measured(0.1_c_double), measured(0.05_c_double), measured(1.0e5_c_double), &
                              measured(0.99e5_c_double, 1.0e3_c_double), measured(1.4_c_double), out, status)
    call expect(status == 0 .and. .not. ieee_is_nan(out%std_dev) .and. out%std_dev >= 0, &
                'a seam within two std_dev still returns success', failures)
  end subroutine check_seams

  subroutine check_plain(failures)
    integer, intent(inout) :: failures
    real(c_double) :: k
    real(c_float) :: k32
    integer(c_int32_t) :: status

    call change_k_basis(0.5_c_double, 0.05_c_double, 0.1_c_double, k, status)
    call expect(status == 0 .and. abs(k - 0.03125_c_double) < 1.0e-12_c_double, 'plain f64 call is unchanged', failures)
    call change_k_basis(0.5_c_float, 0.05_c_float, 0.1_c_float, k32, status)
    call expect(status == 0, 'plain f32 call is unchanged', failures)
  end subroutine check_plain

end program check_uncertain
