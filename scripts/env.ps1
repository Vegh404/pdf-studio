# Mengaktifkan tool di D:\Software\tools untuk jendela PowerShell ini saja.
# Pemakaian: . .\scripts\env.ps1
$tools = if ($env:PDF_STUDIO_TOOLS) { $env:PDF_STUDIO_TOOLS } else { 'D:\Software\tools' }
$env:RUSTUP_HOME = "$tools\rustup"
$env:CARGO_HOME = "$tools\cargo"
$env:npm_config_cache = "$tools\npm-cache"
$env:PATH = "$tools\cargo\bin;$tools\mingw\mingw64\bin;$tools\qpdf\bin;$env:PATH"
