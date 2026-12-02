#!/bin/sh
set -eu
dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
export OFS_ARGC=$#
i=0
for arg do
    i=$((i+1))
    export "OFS_ARG_$i=$arg"
done
retry_file="${TMPDIR:-/tmp}/ofs-retry-$$.tmp"
rm -f "$retry_file"
trap 'rm -f "$retry_file"' EXIT
export OFS_RETRY_FILE="$retry_file"
set +e
"${OPENOCD:-openocd}" -f "$dir/{{JOB_CFG}}"
code=$?
set -e
if [ "$code" -ne 0 ] && [ -f "$retry_file" ]; then
    rm -f "$retry_file"
    printf '%s\n' '[OpenOCD Flash Studio] Auto-retrying with connect_assert_srst...' >&2
    export OFS_RESET_OVERRIDE="reset_config srst_only connect_assert_srst"
    exec "${OPENOCD:-openocd}" -f "$dir/{{JOB_CFG}}"
fi
exit "$code"
