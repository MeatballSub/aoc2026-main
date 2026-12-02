#!/usr/bin/bash

if [[ $# -ne 1 ]]
then
        echo "missing day argument"
        exit -1
fi

DIR=$(dirname $(realpath -e "$0"))
DIR_NAME=$(basename "$DIR")

DAY_NAME=`printf "day%02d" $1`

mkdir -p $DIR/input/$DAY_NAME

cat << EOF > $DIR/src/$DAY_NAME.rs

pub fn part1(input: &[String]) {
    println!("Part 1: {}", input.len());
}

pub fn part2(input: &[String]) {
    println!("Part 2: {}", input.len());
}
EOF

sed -i '/mod util/i mod '$DAY_NAME';' $DIR/src/main.rs
sed -i '/Day List End/i \        ('$1', vec!['$DAY_NAME'::part1, '$DAY_NAME'::part2]),' $DIR/src/main.rs
