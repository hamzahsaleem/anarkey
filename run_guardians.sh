#!/bin/bash

# List of available port numbers
PORTS=(22000 22100 23000 23100 24000 24100 25000 25100 26000 26100)

# Number of processes to run (input parameter)
n=$1

# Curve type (input parameter)
curve=$2

# Check if n is greater than the number of available ports
if [ "$n" -gt "${#PORTS[@]}" ]; then
    echo "Error: Cannot run $n processes. Only ${#PORTS[@]} available."
    exit 1
fi

# Loop to run n processes with different port numbers
for i in $(seq 0 $((n-1))); do
    port=${PORTS[$i]}
    echo "Starting process on port $port with curve $curve"
    RUST_LOG=info ./target/release/key-recovery guardian "$curve" 0.0.0.0:$port &
done

# Wait for all background processes to finish
wait

