#!/usr/bin/env bash
# Gera o RPM do AuraFetch em desktop/empacotamento/linux/saida/ (sem sudo).
# Uso: empacotamento/linux/gerar-rpm.sh   (na pasta desktop)
set -euo pipefail

# #region Caminhos
aqui="$(cd "$(dirname "$0")" && pwd)"
desktop="$(cd "$aqui/../.." && pwd)"
saida="$aqui/saida"
trabalho="$(mktemp -d)"
trap 'rm -rf "$trabalho"' EXIT
# #endregion

# #region Compilação (release, sem a feature qa)
cd "$desktop"
aylis-tool generate AuraFetch.aylisproj >/dev/null
(cd rust && cargo build --release)
binario="${CARGO_TARGET_DIR:-$HOME/.cache/aylis/target}/release/aura_fetch"
versao="$(sed -n 's/^version = "\(.*\)"/\1/p' rust/Cargo.toml | head -1)"
# #endregion

# #region Pacote
mkdir -p "$trabalho/fontes" "$saida"
cp "$aqui/aurafetch.desktop" "$aqui/aurafetch.png" "$desktop/LICENSE" "$desktop/NOTICE" "$trabalho/fontes/"
rpmbuild -bb "$aqui/aurafetch.spec" \
    --define "_topdir $trabalho/rpmbuild" \
    --define "versao $versao" \
    --define "binario $binario" \
    --define "fontes $trabalho/fontes"
cp "$trabalho"/rpmbuild/RPMS/*/aurafetch-*.rpm "$saida/"
ls -1 "$saida"/aurafetch-*.rpm
# #endregion
