#!/usr/bin/env bash
export GIT_ROOT=$(git rev-parse --show-toplevel)
export PRE_COMMIT_PATH=$GIT_ROOT/.git/hooks/pre-commit

echo '
export COLOR="\033[36m"
export CLEAR="\033[0m"

printf "$COLOR==> Checking formatting$CLEAR\n"
cargo fmt --check > /dev/null 2>&1 && {
	printf "$COLOR==> Format is good $CLEAR\n"
} || {
	echo "Format your code with cargo fmt before commit"
	exit 1
}
' > $PRE_COMMIT_PATH

chmod u+x $PRE_COMMIT_PATH
