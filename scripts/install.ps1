# Parley CLI installer for Windows (PowerShell 5.1 and newer)

$Version = "0.1.2"

& {
    $ErrorActionPreference = "Stop"
    $ProgressPreference = "SilentlyContinue"

    function Say($Text, $Color = "Gray") { Write-Host "  $Text" -ForegroundColor $Color }

    function Get-File($Url, $Path, [switch]$Bar) {
        $request = [Net.HttpWebRequest]::Create($Url)
        $request.UserAgent = "parley-installer"
        $request.Timeout = 30000
        $response = $request.GetResponse()
        try {
            $total = $response.ContentLength
            $source = $response.GetResponseStream()
            $target = [IO.File]::Create($Path)
            try {
                $buffer = New-Object byte[] 65536
                $done = 0
                $shown = -1
                while (($read = $source.Read($buffer, 0, $buffer.Length)) -gt 0) {
                    $target.Write($buffer, 0, $read)
                    $done += $read
                    if ($Bar -and $total -gt 0) {
                        $percent = [int][Math]::Floor($done * 100 / $total)
                        if ($percent -ne $shown) {
                            $shown = $percent
                            $filled = [int][Math]::Floor($percent * 30 / 100)
                            Write-Host -NoNewline ("`r  [{0}{1}] {2,3}%" -f ("#" * $filled), (" " * (30 - $filled)), $percent) -ForegroundColor Cyan
                        }
                    }
                }
                if ($total -gt 0 -and $done -ne $total) { throw "Download was cut off. Please run the installer again." }
            }
            finally { $target.Dispose(); $source.Dispose() }
        }
        finally { $response.Close() }
        if ($Bar) { Write-Host "" }
    }

    function Step($Label, [scriptblock]$Work) {
        $frames = "-", "\", "|", "/"
        for ($i = 0; $i -lt 8; $i++) {
            Write-Host -NoNewline ("`r  {0} {1}..." -f $frames[$i % 4], $Label) -ForegroundColor Cyan
            Start-Sleep -Milliseconds 80
        }
        Write-Host -NoNewline ("`r" + (" " * ($Label.Length + 10)) + "`r")
        & $Work
        Say "+ $Label" Green
    }

    $temp = $null
    try {
        [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

        Write-Host @'

   ____            _
  |  _ \ __ _ _ __| | ___ _   _
  | |_) / _` | '__| |/ _ \ | | |
  |  __/ (_| | |  | |  __/ |_| |
  |_|   \__,_|_|  |_|\___|\__, |
                          |___/
'@ -ForegroundColor Magenta
        Write-Host ""
        Say "Parley v$Version" White
        Write-Host ""

        # Ask the machine itself, so an emulated shell on ARM64 is detected correctly
        $cpu = (Get-ItemProperty "HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Environment").PROCESSOR_ARCHITECTURE
        switch ($cpu) {
            "AMD64" { $arch = "x86_64" }
            "ARM64" { $arch = "aarch64" }
            default { throw "No prebuilt binary for $cpu. Try: cargo install parley-api-cli" }
        }

        $archive = "parley-api-cli-$arch-pc-windows-msvc.zip"
        $url = "https://github.com/nexmentorg/parley/releases/download/v$Version/$archive"
        $installDir = Join-Path $env:USERPROFILE ".local\bin"
        $exe = Join-Path $installDir "parley.exe"
        $temp = Join-Path ([IO.Path]::GetTempPath()) ("parley-" + [Guid]::NewGuid())
        New-Item -ItemType Directory -Path $temp | Out-Null

        Say "Platform: Windows ($arch)"
        Say "Downloading $archive" White
        Get-File $url "$temp\$archive" -Bar
        Get-File "$url.sha256" "$temp\sum"

        $want = ((Get-Content "$temp\sum" -Raw).Trim() -split "\s+")[0]
        if ((Get-FileHash "$temp\$archive" -Algorithm SHA256).Hash -ne $want) {
            throw "Checksum mismatch. Please run the installer again."
        }
        Say "+ Checksum verified" Green

        Step "Extracting package" { Expand-Archive "$temp\$archive" -DestinationPath "$temp\out" -Force }

        $new = Get-ChildItem "$temp\out" -Recurse -Filter parley.exe | Select-Object -First 1
        if (-not $new) { throw "No parley.exe inside the archive." }

        Step "Checking the binary" {
            & $new.FullName --help | Out-Null
            if ($LASTEXITCODE -ne 0) { throw "This binary cannot run on your system. Try: cargo install parley-api-cli" }
        }

        Step "Installing to ~\.local\bin" {
            New-Item -ItemType Directory -Path $installDir -Force | Out-Null
            # A running program cannot be overwritten, but it can be renamed
            $old = "$exe.old"
            if (Test-Path $exe) { Move-Item $exe $old -Force }
            try { Copy-Item $new.FullName $exe -Force }
            catch {
                if (Test-Path $old) { Move-Item $old $exe -Force }
                throw
            }
            Remove-Item $old -Force -ErrorAction SilentlyContinue
        }

        Write-Host ""
        Say "Installation complete" Green
        Write-Host ""

        if (-not $env:PARLEY_NO_MODIFY_PATH) {
            $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey("Environment", $true)
            $path = [string]$key.GetValue("Path", "", "DoNotExpandEnvironmentNames")
            $entries = @($path -split ";" | Where-Object { $_ })
            if ($entries -notcontains $installDir) {
                $key.SetValue("Path", (($entries + $installDir) -join ";"), "ExpandString")
                # Tell Windows the environment changed
                [Environment]::SetEnvironmentVariable("PARLEY_TMP", "1", "User")
                [Environment]::SetEnvironmentVariable("PARLEY_TMP", $null, "User")
                Say "Added to your PATH. Open a new terminal to use parley." Yellow
                Write-Host ""
            }
            $key.Close()
            if (($env:Path -split ";") -notcontains $installDir) { $env:Path += ";$installDir" }
        }
        else { Say "Add $installDir to your PATH." Yellow }

        Say "Run parley --help for help" Cyan
        Write-Host ""
    }
    catch {
        Write-Host ""
        Say "x $($_.Exception.Message)" Red
        Write-Host ""
    }
    finally {
        if ($temp -and (Test-Path $temp)) { Remove-Item $temp -Recurse -Force -ErrorAction SilentlyContinue }
    }
}