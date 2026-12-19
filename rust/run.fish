#!/usr/bin/env fish

set xs (for i in (seq 1 5);math "$i *1000 ";end)
cargo run -p driver --bin simple --release -- -i $xs
