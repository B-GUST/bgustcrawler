#!/usr/bin/env bash
# ==============================================================================
# bgustcrawler — Model Downloader (SmolLM2 tokenizer)
#
# Downloads the NLP tokenizer (tokenizer.json) from the bgustcrawler GitHub
# Release (assets of tag v0.3.0), verifies SHA256, and stores it in models/
# (gitignored). The model is NOT bundled inside the cargo crate.
#
# Third-party notice: the SmolLM2-135M tokenizer is (c) Hugging Face,
# licensed Apache-2.0 — see LICENSES/SmolLM2.txt and NOTICE.
#
# Usage:
#   bash scripts/download_models.sh            # interactive confirmation
#   bash scripts/download_models.sh --force    # skip confirmation / redownload
#   bash scripts/download_models.sh --dir PATH # custom output dir
# ==============================================================================

set -euo pipefail

REPO="B-GUST/bgustcrawler"
TAG="v0.3.0"
BASE_URL="https://github.com/${REPO}/releases/download/${TAG}"
# Development fallback (used only if the GitHub Release assets are not yet up):
HF_BASE="https://huggingface.co/HuggingFaceTB/SmolLM2-135M-Instruct/resolve/main"
HF_PATH="tokenizer.json"

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MODELS_DIR="${ROOT_DIR}/models/nlp-core"

# tokenizer.json | 9ca9acddb6525a194ec8ac7a87f24fbba7232a9a15ffa1af0c1224fcd888e47c
declare -A FILES=(
  ["tokenizer.json"]="9ca9acddb6525a194ec8ac7a87f24fbba7232a9a15ffa1af0c1224fcd888e47c"
)

FORCE=0
while [[ $# -gt 0 ]]; do
  case "$1" in
    --force) FORCE=1; shift ;;
    --dir) MODELS_DIR="$2"; shift 2 ;;
    *) echo "Unknown option: $1"; exit 1 ;;
  esac
done

mkdir -p "$MODELS_DIR"

# --- Interactive confirmation (unless --force) --------------------------------
if [ "$FORCE" -ne 1 ] && [ -t 0 ]; then
  echo "El análisis legal requiere el tokenizer SmolLM2 (~2 MB, Apache-2.0)."
  echo "Descarga desde el release ${TAG} de GitHub: ${BASE_URL}"
  read -rp "¿Descargar ahora? [Sí/Después] " ans
  case "$ans" in
    [sSyY]*) ;;
    *)
      echo "Descarga omitida. analyze_legal devolverá BGUST_MODELS_MISSING."
      echo "Para descargar más tarde: bash scripts/download_models.sh"
      exit 0
      ;;
  esac
fi

# --- Download + verify --------------------------------------------------------
echo "==> Descargando modelos a ${MODELS_DIR}"
ok=1
for name in "${!FILES[@]}"; do
  expected="${FILES[$name]}"
  dest="${MODELS_DIR}/${name}"

  if [ -f "$dest" ]; then
    actual="$(sha256sum "$dest" | awk '{print $1}')"
    if [ "$actual" = "$expected" ]; then
      echo "  ✔ ${name} ya presente (SHA256 OK)"
      continue
    fi
    echo "  ⚠ ${name} presente pero hash inválido — re-descargando"
  fi

  # Prefer GitHub Release; fall back to HF dev mirror if 404.
  echo "  ↓ ${name} ..."
  if curl -fsSL --retry 2 "${BASE_URL}/${name}" -o "$dest" 2>/dev/null; then
    :
  else
    echo "  (release no disponible aún, usando mirror de desarrollo)"
    curl -fsSL --retry 2 "${HF_BASE}/${HF_PATH}" -o "$dest" || { echo "  ✘ fallo descarga ${name}"; ok=0; continue; }
  fi

  actual="$(sha256sum "$dest" | awk '{print $1}')"
  if [ "$actual" != "$expected" ]; then
    echo "  ✘ ${name}: hash no coincide"
    echo "    esperado: ${expected}"
    echo "    obtenido: ${actual}"
    ok=0
  else
    echo "  ✔ ${name} OK"
  fi
done

if [ "$ok" -ne 1 ]; then
  echo "==> ERROR: la verificación SHA256 falló. No usar los modelos."
  exit 1
fi

echo "==> Modelos listos:"
ls -la "$MODELS_DIR"
echo "==> Listo. analyze_legal usará el NLP Core local."