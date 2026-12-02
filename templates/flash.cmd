@echo off
setlocal DisableDelayedExpansion
if not defined OPENOCD set "OPENOCD=openocd"
set "OFS_ARGC=0"
set "OFS_JOB=%~dp0{{JOB_CFG}}"
set "OFS_RETRY_FILE=%TEMP%\ofs-retry-%RANDOM%%RANDOM%.tmp"
if exist "%OFS_RETRY_FILE%" del /q "%OFS_RETRY_FILE%" >nul 2>&1
:next
if "%~1"=="" goto run
set /a OFS_ARGC+=1 >nul
set "OFS_ARG_%OFS_ARGC%=%~1"
shift
goto next
:run
"%OPENOCD%" -f "%OFS_JOB%"
set "OFS_CODE=%errorlevel%"
if not "%OFS_CODE%"=="0" if exist "%OFS_RETRY_FILE%" (
    del /q "%OFS_RETRY_FILE%" >nul 2>&1
    echo [OpenOCD Flash Studio] Auto-retrying with connect_assert_srst...
    set "OFS_RESET_OVERRIDE=reset_config srst_only connect_assert_srst"
    "%OPENOCD%" -f "%OFS_JOB%"
    set "OFS_CODE=%errorlevel%"
)
if exist "%OFS_RETRY_FILE%" del /q "%OFS_RETRY_FILE%" >nul 2>&1
exit /b %OFS_CODE%
