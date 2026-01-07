@ECHO OFF
SETLOCAL

REM Capture the output of the jj commands
FOR /f "delims=" %%i IN ('jj config get user.name') DO SET "name=%%i"
FOR /f "delims=" %%i IN ('jj config get user.email') DO SET "email=%%i"

signoff.exe "%name% <%email%>" %*
