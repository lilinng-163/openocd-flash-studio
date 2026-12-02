# Examples: .\flash.ps1 flash -Firmware .\build\app.elf
#           .\flash.ps1 erase -Address 0x08000000 -Length 0x4000
$ErrorActionPreference = 'Stop'
$cliArgs = $args
$openocd = if ($env:OPENOCD) { $env:OPENOCD } else { 'openocd' }
$jobCfg = Join-Path $PSScriptRoot '{{JOB_CFG}}'
$retryFile = Join-Path ([System.IO.Path]::GetTempPath()) ("ofs-retry-$PID-" + [guid]::NewGuid().ToString('N') + '.tmp')

function Invoke-OpenOcd([string]$ResetOverride) {
    $info = New-Object System.Diagnostics.ProcessStartInfo
    $info.UseShellExecute = $false
    $info.FileName = $openocd
    $info.Arguments = '-f "' + $jobCfg + '"'
    $info.WorkingDirectory = (Get-Location).ProviderPath
    $info.EnvironmentVariables['OFS_ARGC'] = [string]$cliArgs.Count
    $info.EnvironmentVariables['OFS_RETRY_FILE'] = $retryFile
    if ($ResetOverride) {
        $info.EnvironmentVariables['OFS_RESET_OVERRIDE'] = $ResetOverride
    }
    for ($i = 0; $i -lt $cliArgs.Count; $i++) {
        $info.EnvironmentVariables['OFS_ARG_' + ($i + 1)] = [string]$cliArgs[$i]
    }
    $child = [System.Diagnostics.Process]::Start($info)
    try {
        $child.WaitForExit()
        return $child.ExitCode
    } finally {
        $child.Dispose()
    }
}

try {
    $code = Invoke-OpenOcd ''
    if ($code -ne 0 -and (Test-Path -LiteralPath $retryFile)) {
        Remove-Item -LiteralPath $retryFile -Force -ErrorAction SilentlyContinue
        Write-Host '[OpenOCD Flash Studio] 普通连接失败，自动切换为复位下连接 (connect_assert_srst) 重试...'
        $code = Invoke-OpenOcd 'reset_config srst_only connect_assert_srst'
    }
    exit $code
} finally {
    Remove-Item -LiteralPath $retryFile -Force -ErrorAction SilentlyContinue
}
