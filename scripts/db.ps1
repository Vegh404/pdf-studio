# Mengelola PostgreSQL development (port 5433), terpisah dari service di port 5432.
# Pemakaian: .\scripts\db.ps1 start | stop | status
param([Parameter(Mandatory)][ValidateSet('start', 'stop', 'status')][string]$Action)
$tools = if ($env:PDF_STUDIO_TOOLS) { $env:PDF_STUDIO_TOOLS } else { 'D:\Software\tools' }
$pgBin = if ($env:PDF_STUDIO_PG_BIN) { $env:PDF_STUDIO_PG_BIN } else { 'C:\Program Files\PostgreSQL\17\bin' }
$data = "$tools\pgdata"
switch ($Action) {
    'start' {
        & "$pgBin\pg_isready.exe" -q -h localhost -p 5433
        if ($LASTEXITCODE -eq 0) { 'Database sudah berjalan di port 5433.'; exit 0 }
        Start-Process "$pgBin\pg_ctl.exe" -WindowStyle Hidden -ArgumentList '-D', "`"$data`"", '-l', "`"$data\server.log`"", 'start'
        foreach ($i in 1..30) {
            & "$pgBin\pg_isready.exe" -q -h localhost -p 5433
            if ($LASTEXITCODE -eq 0) { 'Database siap di port 5433.'; exit 0 }
            Start-Sleep -Milliseconds 500
        }
        Write-Error "Database tidak merespons. Periksa $data\server.log"
        exit 1
    }
    'stop' { & "$pgBin\pg_ctl.exe" -D $data -m fast stop; exit $LASTEXITCODE }
    'status' { & "$pgBin\pg_isready.exe" -h localhost -p 5433; exit $LASTEXITCODE }
}
