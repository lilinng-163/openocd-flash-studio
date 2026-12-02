#!/bin/sh
set -eu
dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
export OFS_ARGC=$#
i=0
for arg do
    i=$((i+1))
    export "OFS_ARG_$i=$arg"
done
exec "${OPENOCD:-openocd}" -f "$dir/job.cfg"
