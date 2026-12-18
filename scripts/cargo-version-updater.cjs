// #region Atualizador de versão do Cargo.toml
// Lê e grava a versão do [package] do Cargo.toml para o commit-and-tag-version.
const RE = /^(\[package\][\s\S]*?\nversion\s*=\s*")([^"]+)(")/m;

module.exports.readVersion = (contents) => contents.match(RE)[2];

module.exports.writeVersion = (contents, version) => contents.replace(RE, `$1${version}$3`);
// #endregion
