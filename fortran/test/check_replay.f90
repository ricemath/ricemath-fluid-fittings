! Replays every row of the fixture copies in test/fixtures/ through the Fortran module,
! then checks error handling. Run from the fortran/ folder: fpm test.
program check_replay
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
  use ricemath_fluidfittings
  use replay_dispatch
  implicit none
  integer :: failures
  failures = 0
  call replay_file('test/fixtures/values.tsv', .false., 2.0_c_double**(-52), failures)
  call replay_file('test/fixtures/values_f32.tsv', .true., 2.0_c_double**(-23), failures)
  call check_errors(failures)
  if (failures /= 0) then
    print '(a,i0,a)', 'FAILED: ', failures, ' checks'
    error stop 1
  end if
  print '(a)', 'all checks passed'

contains

  subroutine split_tabs(line, fields, n)
    character(len=*), intent(in) :: line
    character(len=64), intent(out) :: fields(16)
    integer, intent(out) :: n
    integer :: i, start
    n = 0
    fields = ''
    start = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(min(i, len(line)):min(i, len(line))) == char(9)) then
        n = n + 1
        if (n <= 16 .and. i > start) fields(n) = line(start:i - 1)
        start = i + 1
      end if
    end do
  end subroutine split_tabs

  subroutine replay_file(path, single, eps, failures)
    character(len=*), intent(in) :: path
    logical, intent(in) :: single
    real(c_double), intent(in) :: eps
    integer, intent(inout) :: failures
    character(len=1024) :: line
    character(len=64) :: f(16)
    character(len=64) :: withdrawn(200)
    integer :: nwithdrawn, w
    real(c_double) :: a(7), got, o, scale, k, x, bound
    integer(c_int32_t) :: status
    integer :: unit, ios, n, i, rows, errrows, kind_want
    logical :: known

    rows = 0
    errrows = 0
    call read_withdrawn(withdrawn, nwithdrawn)
    open (newunit=unit, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      print '(2a)', 'cannot open ', path
      failures = failures + 1
      return
    end if
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      call split_tabs(line, f, n)
      if (trim(f(1)) == 'function') cycle
      a = 0
      do i = 1, 7
        if (trim(f(i + 1)) /= '-') read (f(i + 1), *) a(i)
      end do
      ! A function that docs/withdrawn.txt names has no value to replay.
      known = .false.
      do w = 1, nwithdrawn
        if (trim(f(1)) == trim(withdrawn(w))) known = .true.
      end do
      if (trim(f(1)) == 'mass_flow' .or. trim(f(1)) == 'differential_pressure') then
        if (a(1) >= 3.0_c_double .and. a(1) <= 5.0_c_double) known = .true.
      end if
      if (known) cycle
      if (single) then
        call call_f32(trim(f(1)), a, got, status, known)
      else
        call call_f64(trim(f(1)), a, got, status, known)
      end if
      rows = rows + 1
      if (.not. known) then
        print '(3a)', path, ': no call for ', trim(f(1))
        failures = failures + 1
        cycle
      end if
      if (trim(f(9)) /= '-') then
        errrows = errrows + 1
        if (f(9)(1:5) == 'NoVal') then
          kind_want = RM_NO_VALUE
        else
          kind_want = RM_INVALID_INPUT
        end if
        if (status == 0 .or. error_kind(status) /= kind_want .or. .not. ieee_is_nan(got)) then
          print '(4a,i0)', path, ': ', trim(f(1)), ' expected an error, status ', status
          failures = failures + 1
        end if
        cycle
      end if
      read (f(10), *) o
      read (f(11), *) scale
      read (f(12), *) k
      bound = k * eps * scale
      if (status /= 0) then
        print '(4a,i0)', path, ': ', trim(f(1)), ' failed with status ', status
        failures = failures + 1
      else if (.not. (abs(got - o) <= bound)) then
        print '(4a,es24.16,a,es24.16)', path, ': ', trim(f(1)), ' got ', got, ' want ', o
        failures = failures + 1
      else if (trim(f(13)) /= '-') then
        read (f(13), *) x
        if (.not. (abs(got - x) <= bound + abs(x - o))) then
          print '(4a,es24.16)', path, ': ', trim(f(1)), ' differs from the second value ', got
          failures = failures + 1
        end if
      end if
    end do
    close (unit)
    print '(2a,i0,a,i0,a)', path, ': ', rows, ' rows, ', errrows, ' error rows'
    if (rows < 100 .or. errrows == 0) then
      print '(a)', 'too few rows'
      failures = failures + 1
    end if
  end subroutine replay_file

  ! The names that docs/withdrawn.txt lists whole (no bracket part). Run from fortran/.
  subroutine read_withdrawn(names, n)
    character(len=64), intent(out) :: names(200)
    integer, intent(out) :: n
    character(len=1024) :: line
    integer :: unit, ios, tab
    n = 0
    names = ''
    open (newunit=unit, file='../docs/withdrawn.txt', status='old', action='read', iostat=ios)
    if (ios /= 0) then
      print '(a)', 'cannot open ../docs/withdrawn.txt'
      error stop 1
    end if
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      tab = index(line, char(9))
      if (tab < 2) cycle
      if (index(line(1:tab - 1), '[') > 0) cycle
      n = n + 1
      names(n) = line(1:tab - 1)
    end do
    close (unit)
  end subroutine read_withdrawn

  subroutine check_errors(failures)
    integer, intent(inout) :: failures
    real(c_double) :: r, nan
    real(c_float) :: r32
    integer(c_int32_t) :: status

    nan = ieee_value_nan()
    ! A rejected input gives a status, and the program goes on.
    call cv_to_k(nan, 0.05_c_double, r, status)
    call expect(status /= 0 .and. error_kind(status) == RM_INVALID_INPUT .and. error_position(status) == 0 &
                .and. ieee_is_nan(r), 'NaN Cv is rejected with its position', failures)
    call expect(error_kind_name(status) == 'invalid_input', 'kind name of invalid input', failures)
    call cv_to_k(-1.0_c_float, 0.05_c_float, r32, status)
    call expect(status /= 0 .and. ieee_is_nan(r32), 'negative Cv is rejected in single precision', failures)
    call expect(error_kind(0_c_int32_t) == 0 .and. error_position(0_c_int32_t) == -1, 'status 0', failures)
    call entrance_sharp(r, status)
    call expect(status == 0 .and. r > 0, 'entrance_sharp has no input', failures)
    call expect(len(version()) > 0, 'version text', failures)
  end subroutine check_errors

  function ieee_value_nan() result(v)
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    real(c_double) :: v
    v = ieee_value(v, ieee_quiet_nan)
  end function ieee_value_nan

  subroutine expect(ok, what, failures)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    integer, intent(inout) :: failures
    if (.not. ok) then
      print '(2a)', 'FAIL: ', what
      failures = failures + 1
    end if
  end subroutine expect

end program check_replay
