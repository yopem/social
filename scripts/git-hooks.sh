#!/usr/bin/env bash
set -euo pipefail

report_files() {
  local path
  while IFS= read -r -d '' path; do
    case "$path" in
      *.rs|*.ts|*.tsx|*.mts|*.cts|*.js|*.jsx|*.mjs|*.cjs|*.json|*.css|*.html|*.md|*.toml|*.yaml|*.yml|*.lock|*.svg|*.png|*.ico|*.webmanifest|*.sql|*.sh|.gitignore|.env.example|.node-version|LICENSE|Dockerfile) ;;
      *) printf 'Warning: unsupported changed file type requires review: %q\n' "$path" >&2 ;;
    esac
  done
}

check_step() {
  local label=$1 started=$SECONDS status=0
  shift
  printf 'Checking: %s\n' "$label"
  "$@" || status=$?
  printf '%s: %ss (exit %s)\n' "$label" "$((SECONDS - started))" "$status"
  return "$status"
}

install_frontend() {
  local cache=$1 key=$2 receipt=$3
  if [[ -n $key && ! -e node_modules && ! -L node_modules ]]; then
    if [[ -d $cache/node_modules && -f $cache/key && $(< "$cache/key") == "$key" ]]; then
      mv -- "$cache/node_modules" node_modules
    else
      rm -rf -- "$cache/node_modules"
    fi
    rm -f -- "$cache/key"
    check_step install vp install --frozen-lockfile
    printf '%s\n' "$key" > "$receipt"
  else
    check_step install vp install --frozen-lockfile
  fi
}

check_staged_files() {
  local paths=$1 rust_target=$2 cache=$3 key=$4 receipt=$5
  local path frontend_types=false rust_check=false
  local -a format_files=() lint_files=()
  while IFS= read -r -d '' path; do
    case "$path" in
      *.ts|*.tsx|*.mts|*.cts|*.js|*.jsx|*.mjs|*.cjs|tsconfig*.json|package.json|pnpm-lock.yaml|pnpm-workspace.yaml|.node-version)
        frontend_types=true ;;
      *.rs|Cargo.toml|Cargo.lock|.cargo/*|rust-toolchain.toml|database/schema/*|tests/*.pem)
        rust_check=true ;;
    esac
    if [[ -L $path ]]; then
      printf 'Warning: cannot check staged symbolic link: %q\n' "$path" >&2
      continue
    fi
    [[ -f $path ]] || continue
    case "$path" in
      *.sh) bash -n -- "./$path" ;;
      *.rs)
        # Read from stdin so rustfmt does not follow module files.
        rustfmt --edition 2024 --emit stdout < "$path" |
          diff -u --label "$path" --label "$path (formatted)" -- "./$path" -
        ;;
      *.ts|*.tsx|*.mts|*.cts|*.js|*.jsx|*.mjs|*.cjs)
        lint_files+=("./$path")
        format_files+=("./$path")
        ;;
      resources/views/*|pnpm-lock.yaml) ;;
      *.json|*.css|*.html|*.toml|*.yaml|*.yml|*.webmanifest)
        format_files+=("./$path") ;;
    esac
  done < "$paths"

  if (( ${#format_files[@]} )) || [[ $frontend_types == true ]]; then
    install_frontend "$cache" "$key" "$receipt"
    if (( ${#format_files[@]} )); then
      check_step format vp fmt --check --no-error-on-unmatched-pattern "${format_files[@]}"
    fi
    if (( ${#lint_files[@]} )); then
      check_step lint vp lint --no-error-on-unmatched-pattern "${lint_files[@]}"
    fi
    if [[ $frontend_types == true ]]; then check_step types vp run types:check; fi
  fi
  if [[ $rust_check == true ]]; then
    CARGO_TARGET_DIR="$rust_target" check_step clippy cargo clippy --all-targets --locked -- -D warnings
  fi
}

cleanup_snapshot() {
  local temporary=$1 snapshot=$2 cache=$3 started=$SECONDS
  if [[ -f $temporary/install-ok && -d $snapshot/node_modules && ! -L $snapshot/node_modules ]]; then
    mv -- "$snapshot/node_modules" "$cache/node_modules"
    mv -- "$temporary/install-ok" "$cache/key"
  fi
  rm -rf -- "$snapshot" "$temporary"
  printf 'Cleanup: %ss\n' "$((SECONDS - started))"
}

check_snapshot() (
  local tree=$1 base=${2:-} temporary snapshot path git_dir rust_target cache_dir cache cache_lock key= started=$SECONDS
  git_dir=$(git rev-parse --path-format=absolute --git-common-dir)
  rust_target=$git_dir/hook-target
  cache_dir="${XDG_CACHE_HOME:-$HOME/.cache}/git-hook-snapshots"
  (umask 077; mkdir -p "$cache_dir")
  temporary=$(mktemp -d "$cache_dir/snapshot.XXXXXXXX")
  snapshot=$temporary/snapshot
  cache=
  trap 'rm -rf -- "$temporary"' EXIT
  if command -v flock >/dev/null && git cat-file -e "$tree:pnpm-lock.yaml"; then
    cache=$cache_dir/repo.$(printf '%s' "$git_dir" | git hash-object --stdin)
    (umask 077; mkdir -p "$cache")
    exec {cache_lock}>"$cache/lock"
    flock "$cache_lock"
    # pnpm links can contain absolute paths. Keep the install path fixed.
    snapshot=$cache/snapshot
    key=$(git ls-tree "$tree" -- package.json pnpm-lock.yaml pnpm-workspace.yaml \
      .npmrc .pnpmfile.cjs .pnpmfile.mjs .node-version .node-tool-version .nvmrc \
      .tool-versions mise.toml .mise.toml patches | git hash-object --stdin)
    trap 'cleanup_snapshot "$temporary" "$snapshot" "$cache"' EXIT
    rm -rf -- "$snapshot"
  fi
  mkdir "$snapshot"
  git ls-tree -r "$tree" > "$temporary/tree"
  if grep -q '^160000 ' "$temporary/tree"; then
    echo 'Snapshots with submodules are not supported' >&2
    exit 1
  fi
  GIT_INDEX_FILE="$temporary/index" git read-tree "$tree"
  GIT_INDEX_FILE="$temporary/index" git checkout-index --all --prefix="$snapshot/"
  if [[ -n $base ]]; then
    git diff --name-only -z --no-renames "$base" "$tree" -- > "$temporary/paths"
    report_files < "$temporary/paths"
  else
    git ls-tree -r --name-only -z "$tree" > "$temporary/paths"
  fi
  if [[ -n $key ]] && grep -Eq '(^|[^[:alnum:]_-])(file:|link:|workspace:)' "$snapshot/pnpm-lock.yaml"; then
    key=
  fi
  printf 'Snapshot: %ss\n' "$((SECONDS - started))"
  cd "$snapshot"
  local name
  while IFS='=' read -r name _; do
    [[ $name != GIT_* ]] || unset "$name"
  done < <(env)
  export GIT_CEILING_DIRECTORIES="${snapshot%/*}" LEFTHOOK=0
  if [[ -n $base ]]; then
    check_staged_files "$temporary/paths" "$rust_target" "$cache" "$key" "$temporary/install-ok"
    exit
  fi
  while IFS= read -r -d '' path; do
    if [[ $path == *.sh ]]; then bash -n -- "./$path"; fi
  done < "$temporary/paths"
  printf 'Checking commit: %s\n' "$tree"
  install_frontend "$cache" "$key" "$temporary/install-ok"
  check_step frontend vp run check
  check_step types vp run types:check
  check_step rustfmt cargo fmt -- --check
  CARGO_TARGET_DIR="$rust_target" check_step cargo-check cargo check --all-targets --locked
  CARGO_TARGET_DIR="$rust_target" check_step clippy cargo clippy --all-targets --locked -- -D warnings
)

if [[ ${1:-} == pre-commit && $# == 1 ]]; then
  tree=$(git write-tree)
  base=$(git rev-parse --verify -q HEAD || git mktree </dev/null)
  check_snapshot "$tree" "$base"
  exit
fi
if [[ ${1:-} != pre-push || $# != 3 || -z $2 || -z $3 ]]; then
  echo 'Invalid hook arguments' >&2
  exit 1
fi
remote=$2 url=$3
if ! origin=$(git remote get-url --push --all origin 2>/dev/null); then
  if [[ $remote == origin ]]; then echo 'Cannot resolve origin URL' >&2; exit 1; fi
  exit 0
fi
if [[ $remote != origin ]] && ! printf '%s\n' "$origin" | grep -Fxq -- "$url"; then exit 0; fi

declare -A commits=()
while IFS= read -r line || [[ -n $line ]]; do
  [[ -n $line ]] || continue
  read -r -a fields <<< "$line"
  if [[ ${#fields[@]} != 4 || ! ${fields[1]} =~ ^([0-9a-f]{40}|[0-9a-f]{64})$ || ! ${fields[3]} =~ ^([0-9a-f]{40}|[0-9a-f]{64})$ ]] ||
    { [[ ${fields[0]} != HEAD && ${fields[0]} != '(delete)' ]] && ! git check-ref-format "${fields[0]}"; } ||
    ! git check-ref-format "${fields[2]}"; then
    echo 'Invalid pre-push ref' >&2
    exit 1
  fi
  [[ ! ${fields[1]} =~ ^0+$ ]] || continue
  commit=$(git rev-parse --verify "${fields[1]}^{commit}") || { echo 'Unsupported pushed ref' >&2; exit 1; }
  commits[$commit]=1
done
for commit in "${!commits[@]}"; do
  git ls-tree -r --name-only -z "$commit" | report_files
  check_snapshot "$commit"
done
