! zork comment here
program zork_main
  implicit none
  integer :: zork_count
  character(len=20) :: zork_name = "zork value"
  zork_count = 3
  if (zork_count > 2 .and. .true.) then
    print *, 'zork single', zork_name
  end if
contains
  subroutine zork_run(zork_arg)
    real, intent(in) :: zork_arg
  end subroutine zork_run
end program zork_main
