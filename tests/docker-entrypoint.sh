#!/bin/bash
set -euo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT

export PATH="$tmp:$PATH" COMMAND_LOG="$tmp/commands"
export APP_ENV=production APP_KEY=test-key

printf '%s\n' '#!/bin/bash' 'printf "%s\n" "social $*" >> "$COMMAND_LOG"' > "$tmp/social"
printf '%s\n' '#!/bin/bash' 'exec sleep 60' > "$tmp/node"
chmod +x "$tmp/social" "$tmp/node"

status=0
bash "$root/docker-entrypoint.sh" serve --port 8000 || status=$?
[[ $status == 1 ]]
[[ $(<"$COMMAND_LOG") == 'social serve --port 8000' ]]

bash "$root/docker-entrypoint.sh" migrate --force
[[ $(<"$COMMAND_LOG") == $'social serve --port 8000\nsocial migrate --force' ]]

for command in queue:work schedule:work; do
    bash "$root/docker-entrypoint.sh" "$command" > /dev/null
    [[ $(tail -1 "$COMMAND_LOG") == "social $command" ]]
done

for command in serve queue:work schedule:work; do
    if APP_KEY= bash "$root/docker-entrypoint.sh" "$command" >"$tmp/output" 2>&1; then
        printf '%s must reject a missing APP_KEY\n' "$command" >&2
        exit 1
    fi
    [[ $(<"$tmp/output") == 'Set APP_KEY before starting Social.' ]]
done
