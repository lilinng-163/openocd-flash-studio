# Examples: .\flash.ps1 flash -Firmware .\build\app.elf
#           .\flash.ps1 erase -Address 0x08000000 -Length 0x4000
$ErrorActionPreference = 'Stop'
$info = New-Object System.Diagnostics.ProcessStartInfo
$info.UseShellExecute = $false
$info.FileName = if ($env:OPENOCD) { $env:OPENOCD } else { 'openocd' }
$info.Arguments = '-f "' + (Join-Path $PSScriptRoot 'job.cfg') + '"'
$info.WorkingDirectory = (Get-Location).ProviderPath
$info.EnvironmentVariables['OFS_ARGC'] = [string]$args.Count
for ($i = 0; $i -lt $args.Count; $i++) {
    $info.EnvironmentVariables['OFS_ARG_' + ($i + 1)] = [string]$args[$i]
}
$child = [System.Diagnostics.Process]::Start($info)
try {
    $child.WaitForExit()
    exit $child.ExitCode
} finally {
    $child.Dispose()
}
