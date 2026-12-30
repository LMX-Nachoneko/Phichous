
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

usage() {
    echo "Usage: $0 <lang-id> <lang-name>"
    echo "  lang-id:   BCP 47 language tag, e.g. es-ES"
    echo "  lang-name: Display name in that language, e.g. Español"
    exit 1
}

[[ $

LANG_ID="$1"
LANG_NAME="$2"

if ! [[ "$LANG_ID" =~ ^[a-z]{2,3}-[A-Z]{2,3}$ ]]; then
    echo "Error: lang-id should look like 'en-US' or 'zh-CN'" >&2
    exit 1
fi

for base in prpr phira; do
    ref_dir="$SCRIPT_DIR/$base/locales/en-US"
    new_dir="$SCRIPT_DIR/$base/locales/$LANG_ID"

    if [[ -d "$new_dir" ]]; then
        echo "Warning: $new_dir already exists, skipping file creation"
    else
        mkdir -p "$new_dir"
        for ftl in "$ref_dir"

