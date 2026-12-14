#!/usr/bin/env bash

help_text() {
  cat <<'EOF2'
Run this script to get the jargonlint build for this OS into ~/.local/bin.
Run the same line again to update: the script does nothing when the build is the pinned one.

Run: curl -fsSL https://jargonlint.com/install.sh | bash

First the script has to get https://jargonlint.com/pinned.txt: the version on line 1,
then the sha256 of each build. A release file must match that sha256, or the
script keeps nothing.

Set JARGONLINT_INSTALL_DIR to pick the folder. JARGONLINT_PIN_URL and
JARGONLINT_RELEASE_URL pick where pinned.txt and each build are from.
EOF2
}
set -uo pipefail

me=install

sha256_of() {
  local out
  if command -v sha256sum >/dev/null; then
    out="$(sha256sum <"$1")" || return
  else
    out="$(shasum -a 256 <"$1")" || return
  fi
  echo "${out%% *}"
}

fetch() {
  local bin="$1" part="$2" target="$3" exe="$4"
  local pinned="${part}/pinned.txt"
  curl --proto =https,file --tlsv1.2 -fsSL -o "${pinned}" "${JARGONLINT_PIN_URL:-https://jargonlint.com/pinned.txt}" || {
    echo "${me}: failed to fetch pinned.txt" >&2
    return 2
  }
  local version
  version="$(head -n 1 "${pinned}")" || version=""
  [[ "${version}" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || {
    echo "${me}: no version in pinned.txt" >&2
    return 2
  }

  local have=""
  [[ -x "${bin}/${exe}" ]] && have="$("${bin}/${exe}" --version 2>/dev/null)"
  if [[ "${have%%$'\n'*}" == "jargonlint ${version}" ]]; then
    echo "${me}: jargonlint ${version} is in ${bin} now"
    return 0
  fi

  local base="${JARGONLINT_RELEASE_URL:-https://github.com/muvastco/jargonlint/releases/download/v${version}}"
  local name="jargonlint-${target}.tar.gz"
  echo "${me}: fetch jargonlint ${version} for ${target}" >&2
  curl --proto =https,file --tlsv1.2 -fsSL -o "${part}/${name}" "${base}/${name}" || {
    echo "${me}: failed to fetch ${name}" >&2
    return 2
  }
  local want got
  want="$(awk -v name="${name}" 'NR > 1 && $2 == name { print $1 }' "${pinned}")" || want=""
  got="$(sha256_of "${part}/${name}")" || got=""
  [[ -n "${want}" && "${got}" == "${want}" ]] || {
    echo "${me}: ${name} has a bad sha256" >&2
    return 2
  }
  if ! { tar -xzOf - "${exe}" <"${part}/${name}" >"${part}/.bin" && chmod +x "${part}/.bin" && mv -f "${part}/.bin" "${bin}/${exe}"; }; then
    echo "${me}: failed to put ${exe} in ${bin}" >&2
    return 2
  fi
  echo "${me}: jargonlint ${version} is in ${bin} now"
}

main() {
  case "${1:-}" in
    -h | --help)
      help_text
      return 0
      ;;
    "") ;;
    *)
      echo "${me}: unknown flag: $1" >&2
      return 2
      ;;
  esac

  local os arch target exe=jargonlint
  os="$(uname -s)" || return 2
  arch="$(uname -m)" || return 2
  case "${os}-${arch}" in
    Linux-x86_64) target=x86_64-unknown-linux-musl ;;
    Linux-aarch64 | Linux-arm64) target=aarch64-unknown-linux-musl ;;
    Darwin-x86_64) target=x86_64-apple-darwin ;;
    Darwin-arm64) target=aarch64-apple-darwin ;;
    MINGW*-x86_64 | MSYS*-x86_64 | CYGWIN*-x86_64) target=x86_64-pc-windows-msvc exe=jargonlint.exe ;;
    *)
      echo "${me}: no jargonlint build for ${os} ${arch}; run cargo install jargonlint" >&2
      return 2
      ;;
  esac

  local bin="${JARGONLINT_INSTALL_DIR:-${HOME}/.local/bin}"
  mkdir -p "${bin}" || return 2
  part="$(mktemp -d "${bin}/.part.XXXXXX")" || return 2
  trap 'rm -rf "${part}"' EXIT
  fetch "${bin}" "${part}" "${target}" "${exe}" || {
    echo "${me}: no install; run cargo install jargonlint" >&2
    return 2
  }
  local found
  found="$(command -v "${exe}")" || found=""
  if [[ ! "${found}" -ef "${bin}/${exe}" ]]; then
    echo "${me}: ${exe} on PATH is not the one in ${bin}, so put ${bin} first on PATH" >&2
  fi
}

main "$@"
