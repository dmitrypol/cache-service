#!/usr/bin/env bash
set -euo pipefail

port=5150
if [[ $# -ne 0 ]]; then
    if [[ $# -ne 2 || "$1" != "--port" || ! "$2" =~ ^[1-9][0-9]{0,4}$ || "$2" -gt 65535 ]]; then
        echo "Usage: bash scripts/seed_data.sh [--port PORT]" >&2
        exit 2
    fi
    port=$2
fi

url="http://127.0.0.1:${port}/api/clusters"
existing_names=$(curl --fail --silent --show-error --max-time 5 -- "$url" |
    jq --compact-output 'map(.display_name)')

created=0
skipped=0
while IFS='|' read -r name version memory nodes shards; do
    if jq --exit-status --arg name "$name" 'index($name) != null' <<<"$existing_names" >/dev/null; then
        skipped=$((skipped + 1))
        continue
    fi

    payload=$(jq --null-input --arg name "$name" --arg version "$version" \
        --argjson memory "$memory" --argjson nodes "$nodes" --argjson shards "$shards" '
        {
            display_name: $name,
            software_version: $version,
            cluster_mode: (if $shards == 0 then "nonsharded" else "sharded" end),
            node_memory_in_gbs: $memory,
            node_count: $nodes,
            shard_count: $shards
        }')
    curl --fail --silent --show-error --max-time 5 --header 'Content-Type: application/json' \
        --data "$payload" -- "$url" |
        jq --raw-output '"Created \(.display_name) (\(.lifecycle_state))"'
    created=$((created + 1))
# Display name | software version | GB per node | node count | shard count
done <<'CLUSTERS'
demo-amber|Valkey 9.2|16|2|3
demo-aspen|Redis 7.0|4|1|0
demo-birch|Valkey 7.2|12|2|5
demo-cobalt|Valkey 8.1|8|2|0
demo-fern|Redis 7.0|24|3|7
demo-juniper|Valkey 9.2|6|3|0
demo-maple|Valkey 8.1|32|4|9
demo-onyx|Valkey 7.2|2|1|0
demo-pine|Valkey 9.2|48|2|11
demo-willow|Valkey 8.1|20|5|0
CLUSTERS

printf 'Created %s demo clusters. Skipped %s existing names.\n' "$created" "$skipped"
