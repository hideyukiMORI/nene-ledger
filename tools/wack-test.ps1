# WACK本体を起動せず、補助スクリプトの失敗伝播と報告の分離だけを確認する。
$ErrorActionPreference = 'Stop'
$root = Join-Path ([IO.Path]::GetTempPath()) ('ledger-wack-test-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory $root | Out-Null
$source = Get-Content -Raw -Encoding UTF8 (Join-Path $PSScriptRoot 'wack.ps1')
$appcert = 'C:\Program Files (x86)\Windows Kits\10\App Certification Kit\appcert.exe'
if (-not $source.Contains($appcert)) { throw 'stub置換先が変わったため試験を更新する必要がある' }
$cases = @(
    @{ Name = 'reset-fails'; Reset = 9; Test = 0; Xml = '<REPORT><OVERALL_RESULT>PASS</OVERALL_RESULT></REPORT>'; Write = $true; Success = $false },
    @{ Name = 'test-fails'; Reset = 0; Test = 9; Xml = '<REPORT><OVERALL_RESULT>PASS</OVERALL_RESULT></REPORT>'; Write = $true; Success = $false },
    @{ Name = 'missing-report'; Reset = 0; Test = 0; Xml = ''; Write = $false; Success = $false },
    @{ Name = 'broken-report'; Reset = 0; Test = 0; Xml = '<REPORT'; Write = $true; Success = $false },
    @{ Name = 'valid-report'; Reset = 0; Test = 0; Xml = '<REPORT><OVERALL_RESULT>PASS</OVERALL_RESULT><REQUIREMENTS/></REPORT>'; Write = $true; Success = $true },
    @{ Name = 'warning-report'; Reset = 0; Test = 0; Xml = '<REPORT OVERALL_RESULT="WARNING"><REQUIREMENTS><REQUIREMENT><TEST NAME="GoodCheck" OPTIONAL="FALSE"><MESSAGES /><RESULT><![CDATA[PASS]]></RESULT></TEST><TEST NAME="WarnCheck" OPTIONAL="FALSE"><MESSAGES><MESSAGE TEXT="detail-of-warning" /></MESSAGES><RESULT><![CDATA[WARNING]]></RESULT></TEST></REQUIREMENT></REQUIREMENTS></REPORT>'; Write = $true; Success = $true; Listed = 'WARNING: WarnCheck'; Unlisted = 'GoodCheck' }
)
foreach ($case in $cases) {
    $dir = Join-Path $root $case.Name
    New-Item -ItemType Directory $dir | Out-Null
    $fake = Join-Path $dir 'appcert.cmd'
    $lines = @('@echo off', ('if "%~1"=="reset" exit /b ' + $case.Reset))
    if ($case.Write) { $lines += 'copy /y "%~dp0template.xml" "%~5" >nul' }
    $lines += ('exit /b ' + $case.Test)
    Set-Content -LiteralPath $fake -Encoding ASCII -Value $lines
    Set-Content -LiteralPath (Join-Path $dir 'template.xml') -Encoding UTF8 -Value $case.Xml
    $package = Join-Path $dir 'fixture.msix'
    Set-Content -LiteralPath $package -Value 'stub only; not a package'
    $old = Join-Path $dir 'fixture.wack.xml'
    Set-Content -LiteralPath $old -Value '<REPORT><OVERALL_RESULT>PASS</OVERALL_RESULT></REPORT>'
    $hash = (Get-FileHash -LiteralPath $old).Hash
    $script = Join-Path $dir 'wack.ps1'
    Set-Content -LiteralPath $script -Encoding UTF8 -Value ($source.Replace($appcert, $fake))
    $stdout = Join-Path $dir 'stdout.txt'
    $stderr = Join-Path $dir 'stderr.txt'
    $process = Start-Process -FilePath (Join-Path $PSHOME 'powershell.exe') -ArgumentList @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', ('"' + $script + '"'), '-Package', ('"' + $package + '"')) -WorkingDirectory $dir -Wait -PassThru -RedirectStandardOutput $stdout -RedirectStandardError $stderr
    if (($process.ExitCode -eq 0) -ne $case.Success) { throw "$($case.Name): 想定外の終了コード $($process.ExitCode)。記録: $dir" }
    if ((Get-FileHash -LiteralPath $old).Hash -ne $hash) { throw "$($case.Name): 過去の報告が変わった" }
    $output = Get-Content -Raw $stdout
    if (-not $case.Success -and $output -match 'PASS') { throw "$($case.Name): 失敗時にPASSを表示した" }
    if ($case.Success -and -not $case.Listed -and $output -notmatch 'PASS') { throw "$($case.Name): 正常報告が表示されない" }
    if ($case.Listed -and (-not $output.Contains($case.Listed) -or -not $output.Contains('detail-of-warning'))) { throw "$($case.Name): 合格でない検査とその文が表示されない" }
    if ($case.Unlisted -and ($output.Contains($case.Unlisted) -or $output.Contains('System.Xml'))) { throw "$($case.Name): 合格した検査まで表示した" }
    $reports = @(Get-ChildItem -LiteralPath $dir -Filter 'fixture.*.wack.xml')
    if ($case.Name -eq 'reset-fails' -and $reports.Count -ne 0) { throw 'reset失敗後にtestが実行された' }
    if ($case.Success -and $reports.Count -ne 1) { throw '今回の報告が分離されていない' }
    "$($case.Name): PASS (exit $($process.ExitCode))"
}
"試験記録: $root"
