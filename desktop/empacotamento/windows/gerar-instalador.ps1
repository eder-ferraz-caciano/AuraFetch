# Gera o instalador do AuraFetch para Windows (.msi), com o executável de terminal junto.
# Precisa do aylis-tool com o pacote wix (aylis-tool packages install wix) e do projeto
# confiado nesta pasta (aylis-tool trust AuraFetch.aylisproj).
# Uso: powershell -ExecutionPolicy Bypass -File empacotamento\windows\gerar-instalador.ps1 [-Saida pasta]
param([string]$Saida = "")
$ErrorActionPreference = "Stop"
$projeto = Resolve-Path (Join-Path $PSScriptRoot "..\..")

# O executável de terminal: o aplicativo publicado não tem console
Push-Location (Join-Path $projeto "rust")
try {
    cargo build --release --locked --bin aura_fetch_cli
    if ($LASTEXITCODE -ne 0) { throw "O aura_fetch_cli não compilou." }
    $alvo = (cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json).target_directory
} finally {
    Pop-Location
}
$extras = Join-Path $projeto "runtime\windows"
New-Item -ItemType Directory -Force $extras | Out-Null
Copy-Item (Join-Path $alvo "release\aura_fetch_cli.exe") $extras -Force

$argumentos = @("publish", (Join-Path $projeto "AuraFetch.aylisproj"), "--target", "desktop", "--installer")
if ($Saida) { $argumentos += @("--out", $Saida) }
aylis-tool @argumentos
if ($LASTEXITCODE -ne 0) { throw "A publicação falhou." }
