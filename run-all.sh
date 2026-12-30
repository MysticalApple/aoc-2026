#!/bin/bash

for i in {01..12}; do
    echo "Day $i":
    ./day-$i/target/release/day-$i ./day-$i/input.txt
    echo
done

