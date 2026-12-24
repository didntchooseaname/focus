#!/usr/bin/env bash
set -euo pipefail
for driver in "${LAVAPIPE:-}" /run/opengl-driver/share/vulkan/icd.d/lvp_icd.*.json /usr/share/vulkan/icd.d/lvp_icd.*.json; do
    [ -f "$driver" ] && break
done
[ -f "$driver" ] || { echo "no lavapipe here: set LAVAPIPE to its .json"; exit 2; }
VK_DRIVER_FILES=$driver VK_ICD_FILENAMES=$driver "$1" --headless-daemon "${FONTS:-$(dirname "$0")/../../../assets/fonts}"
