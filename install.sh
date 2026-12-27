#!/bin/sh
# Installs cielR for this user, or updates it to the latest release.
# Usage: curl -fsSL https://raw.githubusercontent.com/ashx-j/cielr/main/install.sh | sh
# CIELR_INSTALL_DIR names another folder than ~/.local/bin.
set -eu

# In a function, so that a download that breaks off runs nothing.
main() {
  if [ "$(uname -s) $(uname -m)" != "Linux x86_64" ]; then
    echo "cielR has no build for this machine. There are builds for Linux and Windows, both for x86-64." >&2
    exit 1
  fi

  folder="${CIELR_INSTALL_DIR:-$HOME/.local/bin}"
  mkdir -p "$folder"
  temp="$(mktemp -d "$folder/.cielr-install.XXXXXX")"
  trap 'rm -rf "$temp"' EXIT
  trap 'exit 1' HUP INT TERM

  curl -fsSL -o "$temp/cielr.tar.gz" https://github.com/ashx-j/cielr/releases/latest/download/cielr-linux-x86_64.tar.gz
  tar -xzf "$temp/cielr.tar.gz" -C "$temp" cielr
  version="$("$temp/cielr" --version)"
  # A rename, so that threads that run keep the program they started with.
  mv -f "$temp/cielr" "$folder/cielr"

  echo "Installed $version in $folder."
  case ":$PATH:" in
    *":$folder:"*) ;;
    *) echo "$folder is not on your PATH. Add it to call cielr from a terminal." ;;
  esac
  echo "To use it in T3 Code, open Settings, Providers, Add provider, \"Set up manually\", then \"Run a local command\"."
  echo "The command is cielr and the argument is acp."
}

main
