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

check_staged_files() {
  local paths=$1 rust_target=$2 path frontend_types=false rust_check=false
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
    vp install --frozen-lockfile
    if (( ${#format_files[@]} )); then
      vp fmt --check --no-error-on-unmatched-pattern "${format_files[@]}"
    fi
    if (( ${#lint_files[@]} )); then
      vp lint --no-error-on-unmatched-pattern "${lint_files[@]}"
    fi
    if [[ $frontend_types == true ]]; then vp run types:check; fi
  fi
  if [[ $rust_check == true ]]; then
    CARGO_TARGET_DIR="$rust_target" cargo clippy --all-targets --locked -- -D warnings
  fi
}

check_snapshot() (
  local tree=$1 base=${2:-} temporary snapshot name path rust_target cache_dir
  rust_target="$(git rev-parse --path-format=absolute --git-common-dir)/hook-target"
  cache_dir="${XDG_CACHE_HOME:-$HOME/.cache}/git-hook-snapshots"
  mkdir -p "$cache_dir"
  temporary=$(mktemp -d "$cache_dir/snapshot.XXXXXXXX")
  trap 'rm -rf "$temporary"' EXIT
  snapshot=$temporary/snapshot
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
  cd "$snapshot"
  while IFS='=' read -r name _; do
    [[ $name != GIT_* ]] || unset "$name"
  done < <(env)
  export GIT_CEILING_DIRECTORIES="$temporary" LEFTHOOK=0
  if [[ -n $base ]]; then
    check_staged_files "$temporary/paths" "$rust_target"
    exit
  fi
  while IFS= read -r -d '' path; do
    if [[ $path == *.sh ]]; then bash -n -- "./$path"; fi
  done < "$temporary/paths"
  for name in install check types fmt cargo-check clippy; do
    printf 'Checking %s: %s\n' "$tree" "$name"
    case "$name" in
      install) vp install --frozen-lockfile ;;
      check) vp run check ;;
      types) vp run types:check ;;
      fmt) cargo fmt -- --check ;;
      cargo-check) CARGO_TARGET_DIR="$rust_target" cargo check --all-targets --locked ;;
      clippy) CARGO_TARGET_DIR="$rust_target" cargo clippy --all-targets --locked -- -D warnings ;;
    esac
  done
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
