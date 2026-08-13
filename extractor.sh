#!/usr/bin/env bash
set -umeTE
set +f
set -o pipefail
export IFS=$'\n'

declare -- from_path=""
declare -- to_path=""

declare -- from=""
declare -- to=""

declare -- key=""
declare -- value=""

declare -- field=""
declare -- name=""

declare -i index=0
declare -i current=0
declare -- arg=""
declare -- pos=""


declare -- from_basepath="${HOME}/projects/work/poems.codes/tools/rust-autocomplete"
declare -- to_basepath="${HOME}/projects/work/poems.codes/tools/cargo-craft"

declare -a from_order=()
declare -A from_to_map=()
from_to_map["${from_basepath}/src"]="${to_basepath}/src/extractor"
from_to_map["${from_basepath}/tests"]="${to_basepath}/tests/extractor"
from_to_map["${to_basepath}/src/extractor/lib.rs"]="${to_basepath}/src/extractor/mod.rs"

from_order=(
    "${from_basepath}/src"
    "${from_basepath}/tests"
    "${to_basepath}/src/extractor/lib.rs"
)


git q

for from_path in ${from_order[@]}; do
    to_path=${from_to_map["${from_path}"]}
    1>&2 echo -e ""
done
