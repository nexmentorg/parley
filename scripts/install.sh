#!/usr/bin/env bash
# Parley CLI installer for macOS, Linux and Windows bash (works with bash and zsh)

VERSION="0.1.2"

main() {
  if [ -n "${ZSH_VERSION:-}" ]; then emulate sh; fi
  set -u
  [ -n "${HOME:-}" ] || { echo "HOME is not set." >&2; exit 1; }

  APP="parley-api-cli"
  BIN="parley"
  BASE_URL="https://github.com/nexmentorg/parley/releases/download/v${VERSION}"
  INSTALL_DIR="${HOME}/.local/bin"
  TMP=""
  JOB=""
  EXT="tar.xz"
  WIN=0

  setup_style
  trap cleanup EXIT
  trap 'exit 130' INT TERM HUP

  banner
  check_tools
  detect_target

  ARCHIVE="${APP}-${TARGET}.${EXT}"
  TMP=$(mktemp -d "${TMPDIR:-/tmp}/parley.XXXXXX") || die "Could not create a temp folder."

  step "Platform" "$PLATFORM"
  step "Target  " "$TARGET"
  printf '\n'

  show_current
  download
  verify
  spin "Extracting package" extract
  spin "Checking the binary" check_binary
  spin "Installing to ~/.local/bin" place
  if [ "$WIN" = 1 ]; then rm -f "$INSTALL_DIR/$BIN.old" 2>/dev/null; fi
  finish
}

setup_style() {
  if [ -t 1 ] && [ -z "${NO_COLOR:-}" ] && [ "${TERM:-dumb}" != "dumb" ]; then
    FANCY=1
    R=$'\033[0m'; B=$'\033[1m'; D=$'\033[2m'
    RED=$'\033[31m'; GRN=$'\033[32m'; YLW=$'\033[33m'
    MAG=$'\033[35m'; CYN=$'\033[36m'
    printf '\033[?25l' # hide cursor
  else
    FANCY=0
    R=""; B=""; D=""; RED=""; GRN=""; YLW=""; MAG=""; CYN=""
  fi

  case "${LC_ALL:-${LC_CTYPE:-${LANG:-}}}" in
    *UTF-8*|*utf-8*|*UTF8*|*utf8*) FRAMES="⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏"; OK="✔"; NO="✖"; DOT="◆" ;;
    *) FRAMES="- \\ | /"; OK="+"; NO="x"; DOT="*" ;;
  esac
}

cleanup() {
  if [ -n "$JOB" ]; then kill "$JOB" 2>/dev/null; fi
  if [ -n "$TMP" ]; then rm -rf "$TMP"; rm -f "$INSTALL_DIR/.$BIN.new.$$"; fi
  if [ "$FANCY" = 1 ]; then printf '\033[?25h'; fi
}

die() {
  printf '\n  %s%s %s%s\n\n' "$RED" "$NO" "$1" "$R" >&2
  exit 1
}

banner() {
  printf '\n'
  printf '%s%s' "$B" "$MAG"
  cat <<'ART'
   ____            _
  |  _ \ __ _ _ __| | ___ _   _
  | |_) / _` | '__| |/ _ \ | | |
  |  __/ (_| | |  | |  __/ |_| |
  |_|   \__,_|_|  |_|\___|\__, |
                          |___/
ART
  printf '%s\n' "$R"
  printf '  %sParley v%s%s\n\n' "$B" "$VERSION" "$R"
}

step() {
  printf '  %s%s%s %s%s%s %s\n' "$MAG" "$DOT" "$R" "$D" "$1" "$R" "$2"
}

check_tools() {
  if command -v curl >/dev/null 2>&1; then DL="curl"
  elif command -v wget >/dev/null 2>&1; then DL="wget"
  else die "Please install curl or wget first."
  fi
  case "$(uname -s)" in
    MINGW*|MSYS*|CYGWIN*)
      command -v unzip >/dev/null 2>&1 || die "Please install unzip, or use the PowerShell installer."
      return 0 ;;
  esac
  command -v tar >/dev/null 2>&1 || die "Please install tar first."
  if [ "$(uname -s)" = "Linux" ]; then
    command -v xz >/dev/null 2>&1 || die "Please install xz (xz-utils) first."
  fi
}

detect_target() {
  os=$(uname -s)
  arch=$(uname -m)

  case "$arch" in
    x86_64|amd64) arch="x86_64" ;;
    arm64|aarch64) arch="aarch64" ;;
    *) die "Unsupported CPU: $arch" ;;
  esac

  case "$os" in
    Darwin)
      # A Rosetta shell reports x86_64 on Apple Silicon
      if [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = "1" ]; then arch="aarch64"; fi
      TARGET="${arch}-apple-darwin"
      PLATFORM="macOS ($arch)"
      ;;
    Linux)
      libc="gnu"
      if ldd --version 2>&1 | grep -qi musl; then libc="musl"; fi
      if [ "$libc" = "musl" ] && [ "$arch" != "x86_64" ]; then
        die "No prebuilt binary for ARM64 musl Linux. Try: cargo install $APP"
      fi
      TARGET="${arch}-unknown-linux-${libc}"
      PLATFORM="Linux ($arch, $libc)"
      ;;
    MINGW*|MSYS*|CYGWIN*)
      # An emulated shell on ARM64 reports x86_64, so ask Windows too
      case "$os ${PROCESSOR_ARCHITECTURE:-} ${PROCESSOR_ARCHITEW6432:-}" in *ARM64*) arch="aarch64" ;; esac
      TARGET="${arch}-pc-windows-msvc"
      PLATFORM="Windows ($arch, bash)"
      EXT="zip"
      BIN="parley.exe"
      WIN=1
      # Same folder as the PowerShell installer
      if [ -n "${USERPROFILE:-}" ] && command -v cygpath >/dev/null 2>&1; then
        INSTALL_DIR="$(cygpath -u "$USERPROFILE")/.local/bin"
      fi
      ;;
    *) die "No prebuilt binary for $os. Try: cargo install $APP" ;;
  esac
}

fetch() { # url, output file
  if [ "$DL" = "curl" ]; then
    curl --proto '=https' --tlsv1.2 -fsSL --retry 3 --connect-timeout 15 --speed-limit 1024 --speed-time 30 -o "$2" "$1"
  else
    wget -q -T 30 -t 3 -O "$2" "$1"
  fi
}

remote_size() {
  if [ "$DL" = "curl" ]; then
    curl -fsSLI "$1" 2>/dev/null
  else
    wget --spider -S "$1" 2>&1
  fi | tr -d '\r' | awk 'tolower($1)=="content-length:" {n=$2} END {print n+0}'
}

draw_bar() { # percent
  [ "$FANCY" = 1 ] || return 0
  width=30
  filled=$(( $1 * width / 100 ))
  hashes=$(printf '%*s' "$filled" '' | tr ' ' '#')
  blanks=$(printf '%*s' "$(( width - filled ))" '')
  printf '\r  %s[%s%s%s%s]%s %s%3d%%%s' \
    "$D" "$R$CYN$B" "$hashes" "$R" "$blanks$D" "$R" "$YLW" "$1" "$R"
}

download() {
  url="${BASE_URL}/${ARCHIVE}"
  printf '  %sDownloading%s %s\n' "$B" "$R" "$ARCHIVE"

  total=$(remote_size "$url")
  fetch "$url" "$TMP/$ARCHIVE" 2>"$TMP/error.log" &
  JOB=$!

  shown=0
  while [ "$shown" -lt 100 ]; do
    if [ -n "$JOB" ] && kill -0 "$JOB" 2>/dev/null; then
      have=0
      if [ -f "$TMP/$ARCHIVE" ]; then have=$(( $(wc -c < "$TMP/$ARCHIVE") )); fi
      if [ "$total" -gt 0 ]; then goal=$(( have * 100 / total )); else goal=95; fi
      if [ "$goal" -gt 99 ]; then goal=99; fi
    else
      if [ -n "$JOB" ]; then
        wait "$JOB" || die "Download failed. Check your internet, or that v$VERSION exists."
        JOB=""
      fi
      goal=100
    fi
    # Glide towards the real progress so the bar stays smooth
    if [ "$shown" -lt "$goal" ]; then
      shown=$(( shown + 2 ))
      if [ "$shown" -gt "$goal" ]; then shown=$goal; fi
    fi
    draw_bar "$shown"
    sleep 0.03
  done
  printf '\n\n'
}

sha_of() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then shasum -a 256 "$1" | awk '{print $1}'
  else return 1
  fi
}

verify() {
  fetch "${BASE_URL}/${ARCHIVE}.sha256" "$TMP/sum" 2>/dev/null || die "Could not download the checksum."
  want=$(awk 'NR==1 {print $1}' "$TMP/sum")
  got=$(sha_of "$TMP/$ARCHIVE") || die "Need sha256sum or shasum to verify the download."
  [ "$want" = "$got" ] || die "Checksum mismatch. Please run the installer again."
  printf '  %s%s%s Checksum verified\n' "$GRN" "$OK" "$R"
}

extract() {
  mkdir -p "$TMP/out" || return 1
  if [ "$EXT" = "zip" ]; then
    unzip -q "$TMP/$ARCHIVE" -d "$TMP/out"
  else
    tar -xf "$TMP/$ARCHIVE" -C "$TMP/out"
  fi
}

show_current() {
  if [ -x "$INSTALL_DIR/$BIN" ]; then
    old=$("$INSTALL_DIR/$BIN" --version 2>/dev/null | head -n 1)
    step "Updating" "${old:-existing install} -> v$VERSION"
    printf '\n'
  fi
}

check_binary() {
  found=$(find "$TMP/out" -type f -name "$BIN" | head -n 1)
  [ -n "$found" ] || { echo "No $BIN binary inside the archive."; return 1; }
  chmod 755 "$found"
  "$found" --help >/dev/null || {
    echo "This binary cannot run on your system. Try: cargo install $APP"
    return 1
  }
}

place() {
  found=$(find "$TMP/out" -type f -name "$BIN" | head -n 1)
  # Windows cannot overwrite a running program, but it can rename it
  if [ "$WIN" = 1 ] && [ -f "$INSTALL_DIR/$BIN" ]; then
    mv -f "$INSTALL_DIR/$BIN" "$INSTALL_DIR/$BIN.old" || return 1
  fi
  mkdir -p "$INSTALL_DIR" &&
    cp "$found" "$INSTALL_DIR/.$BIN.new.$$" &&
    chmod 755 "$INSTALL_DIR/.$BIN.new.$$" &&
    mv -f "$INSTALL_DIR/.$BIN.new.$$" "$INSTALL_DIR/$BIN" # atomic swap
}

spin() { # label, function
  "$2" >"$TMP/error.log" 2>&1 &
  JOB=$!
  if [ "$FANCY" = 1 ]; then
    ticks=0
    # Spin for at least one round, even if the work finishes instantly
    while [ "$ticks" -lt 10 ] || kill -0 "$JOB" 2>/dev/null; do
      for frame in $(printf '%s' "$FRAMES" | tr ' ' '\n'); do
        printf '\r  %s%s%s %s...' "$CYN" "$frame" "$R" "$1"
        ticks=$(( ticks + 1 ))
        sleep 0.08
      done
    done
  fi
  if ! wait "$JOB"; then
    JOB=""
    cat "$TMP/error.log" >&2
    die "$1 failed."
  fi
  JOB=""
  if [ "$FANCY" = 1 ]; then printf '\r\033[K'; fi
  printf '  %s%s%s %s\n' "$GRN" "$OK" "$R" "$1"
}

setup_path() {
  case ":${PATH}:" in *":${INSTALL_DIR}:"*) return 0 ;; esac

  line='export PATH="$HOME/.local/bin:$PATH"'
  case "${SHELL:-}" in
    */zsh) rc="${ZDOTDIR:-$HOME}/.zshrc" ;;
    */bash) if [ "$(uname -s)" = "Darwin" ]; then rc="$HOME/.bash_profile"; else rc="$HOME/.bashrc"; fi ;;
    */fish) rc="$HOME/.config/fish/conf.d/parley.fish"; line='set -gx PATH "$HOME/.local/bin" $PATH' ;;
    *) rc="$HOME/.profile" ;;
  esac
  # macOS bash would stop reading .profile if we created .bash_profile
  if [ "${rc##*/}" = ".bash_profile" ] && [ ! -f "$rc" ]; then rc="$HOME/.profile"; fi

  if [ -z "${PARLEY_NO_MODIFY_PATH:-}" ]; then
    if grep -qsxF "$line" "$rc" ||
      { mkdir -p "${rc%/*}" && printf '\n%s\n' "$line" >>"$rc"; } 2>/dev/null; then
      printf '  %sPATH is set in %s. Open a new terminal to use parley.%s\n\n' "$YLW" "$rc" "$R"
      return 0
    fi
  fi
  printf '  %sAdd this line to %s:%s\n    %s\n\n' "$YLW" "$rc" "$R" "$line"
}

finish() {
  printf '\n  %s%sInstallation complete%s\n\n' "$B" "$GRN" "$R"

  setup_path

  other=$(command -v "$BIN" 2>/dev/null || true)
  if [ -n "$other" ] && [ "$other" != "$INSTALL_DIR/$BIN" ]; then
    printf '  %sAnother %s at %s may run instead of this one.%s\n\n' "$YLW" "$BIN" "$other" "$R"
  fi

  printf '  Run %sparley --help%s for help\n\n' "$B$CYN" "$R"
}

main "$@"