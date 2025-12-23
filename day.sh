#!/usr/bin/env bash

set -euo pipefail

day=$1

if [[ -z "$day" ]]; then
  echo "Usage: $0 <day>"
  exit 1
fi

if [[ ! -d days/day00 ]]; then
  echo "Error: days/day00 does not exist. Make sure to run this script from the root of the repository."
  exit 1
fi

if [[ -d days/day$(printf "%02d" "$day") ]]; then
  echo "Error: days/day$(printf "%02d" "$day") already exists."
  exit 1
fi

day_str=$(printf "%02d" "$day")
day_dir="days/day$day_str"

cp -r days/day00 "$day_dir"

mkdir -p inputs/test/day"$day_str"
mkdir -p inputs/real/day"$day_str"

echo "" > inputs/test/day"$day_str"/part1.txt
echo "" > inputs/real/day"$day_str"/part1.txt

sed -i "s/name = \"day00\"/name = \"day$day_str\"/" "$day_dir"/Cargo.toml

sed -i "s/AdventOfCode::new(0, 2025)/AdventOfCode::new($day, 2025)/" "$day_dir"/src/main.rs
sed -i "s|/day00/|/day$day_str/|g" "$day_dir"/src/main.rs