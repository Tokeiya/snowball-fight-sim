#!/usr/bin/env fish

set hosts blue black clear plastic

for host in $hosts
    rsync -av ./rust/ {$host}:/home/tokeiya3/snow-ball --exclude target/ --exclude .idea/ --exclude *.tsv
    or echo "Failed: $host" >&2
end
