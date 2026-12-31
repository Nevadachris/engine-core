#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
WORKFLOW_DIR="${ROOT_DIR}/.github/workflows"
SUMMARY_TARGET="${GITHUB_STEP_SUMMARY:-/dev/null}"

shopt -s nullglob
workflows=("${WORKFLOW_DIR}"/*.yml "${WORKFLOW_DIR}"/*.yaml)

if [[ ${#workflows[@]} -eq 0 ]]; then
  echo "No workflow files found under ${WORKFLOW_DIR}" >&2
  exit 1
fi

failures=0
rows=()

append_row() {
  local status="$1"
  local file="$2"
  local result="$3"
  rows+=("| ${status} | \`${file}\` | ${result} |")
}

for file in "${workflows[@]}"; do
  rel="${file#${ROOT_DIR}/}"
  file_failed=0
  notes=()

  if ! grep -Eq '^[[:space:]]*permissions:' "${file}"; then
    notes+=("missing \`permissions\`")
    file_failed=1
  fi

  while IFS= read -r line; do
    uses="$(sed -E 's/^[[:space:]]*-[[:space:]]*uses:[[:space:]]*//; s/^[[:space:]]*uses:[[:space:]]*//' <<< "${line}")"
    uses="${uses%%#*}"
    uses="$(xargs <<< "${uses}")"

    [[ -z "${uses}" ]] && continue

    if [[ "${uses}" == ./* || "${uses}" == docker://* ]]; then
      continue
    fi

    if [[ "${uses}" =~ ^[^@]+@[0-9a-f]{40}$ ]]; then
      continue
    fi

    notes+=("unpinned action \`${uses}\`")
    file_failed=1
  done < <(grep -E '^[[:space:]]*(-[[:space:]]*)?uses:[[:space:]]*' "${file}" || true)

  if (( file_failed )); then
    failures=$((failures + 1))
    append_row "❌" "${rel}" "$(IFS='; '; echo "${notes[*]}")"
  else
    append_row "✅" "${rel}" "policy checks passed"
  fi
done

{
  echo "## Workflow governance checklist report"
  echo
  echo "| Status | Workflow | Result |"
  echo "|---|---|---|"
  for row in "${rows[@]}"; do
    echo "${row}"
  done
} >> "${SUMMARY_TARGET}"

if (( failures > 0 )); then
  echo "Workflow governance validation failed in ${failures} file(s)." >&2
  exit 1
fi

echo "Workflow governance validation passed."
