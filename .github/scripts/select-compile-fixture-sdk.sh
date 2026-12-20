#!/usr/bin/env bash
set -euo pipefail

sdk=${1:?provide a pinned SDK version}
case "$sdk" in
  25.2.0|25.3.0) ;;
  *) echo "Unsupported SDK matrix pin: $sdk" >&2; exit 2 ;;
esac

# The current pin already has checked-in lockfiles.
if [[ "$sdk" == 25.3.0 ]]; then
  exit 0
fi

for fixture in auth event storage token; do
  manifest="fixtures/compile-only/$fixture/Cargo.toml"
  sed -i.bak "s/^soroban-sdk = \"=25\.3\.0\"$/soroban-sdk = \"=$sdk\"/" "$manifest"
  rm "$manifest.bak"
  cargo +1.91.0 update --manifest-path "$manifest" -p soroban-sdk --precise "$sdk"
done
