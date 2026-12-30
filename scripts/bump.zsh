#!/usr/bin/env zsh
# Usage: ./scripts/bump.zsh 0.1.3
emulate -L zsh
setopt err_exit no_unset pipe_fail

die() { print -u2 -P "%F{red}error:%f $1"; exit 1 }

new=${1:-}
new=${new#v}
[[ $new =~ '^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$' ]] || die "usage: $0 <version>, e.g. 0.1.3"

cd ${0:A:h:h}   # repo root (this script lives in scripts/)

core=crates/core/Cargo.toml
cli=crates/cli/Cargo.toml
installer=scripts/install.sh
winstaller=scripts/install.ps1
for f in $core $cli $installer $winstaller; do [[ -f $f ]] || die "missing $f"; done

tmp=$(mktemp -d)
trap 'rm -rf $tmp' EXIT

# mode: package = [package] version, dep = dependency on ../core, sh = installer
edit() {
  awk -v v="$new" -v mode="$2" '
    /^\[/ { section = $0; isdep = 0 }
    mode == "package" && section == "[package]" && /^version[ \t]*=/ {
      n += sub(/"[^"]*"/, "\"" v "\"")
    }
    mode == "dep" && /path[ \t]*=[ \t]*"\.\.\/core\/?"/ && /version[ \t]*=[ \t]*"/ {
      n += sub(/version[ \t]*=[ \t]*"[^"]*"/, "version = \"" v "\"")
    }
    mode == "sh" && /^VERSION=/ { n += sub(/"[^"]*"/, "\"" v "\"") }
    mode == "ps1" && /^\$Version[ \t]*=/ { n += sub(/"[^"]*"/, "\"" v "\"") }
    { print }
    END { exit n != 1 }
  ' $1 > $3 || die "$1: expected exactly one $2 version to change"
}

# Prepare everything first, so a failure changes nothing
edit $core package $tmp/core
edit $cli package $tmp/cli-pkg
edit $tmp/cli-pkg dep $tmp/cli
edit $installer sh $tmp/install
edit $winstaller ps1 $tmp/winstall

cat $tmp/core > $core
cat $tmp/cli > $cli
cat $tmp/install > $installer
cat $tmp/winstall > $winstaller

print -P "%F{green}Version set to $new%f"