#!/bin/bash

for i in {01..12}; do
    cd ./day-$i
    cargo build --release
    cd ..
done

