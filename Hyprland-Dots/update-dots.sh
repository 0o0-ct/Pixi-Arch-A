#!/usr/bin/env bash
set -euo pipefail
IFS=$'\n\t'

if [[ -t 1 ]]; then
  BOLD="$(tput bold || true)"
  DIM="$(tput dim || true)"
  RED="$(tput setaf 1 || true)"
  GREEN="$(tput setaf 2 || true)"
  YELLOW="$(tput setaf 3 || true)"
  BLUE="$(tput setaf 4 || true)"
  RESET="$(tput sgr0 || true)"
else
  BOLD=""; DIM=""; RED=""; GREEN=""; YELLOW=""; BLUE=""; RESET=""
fi

log() { printf "%b\n" "${BLUE}==>${RESET} $*"; }
ok() { printf "%b\n" "${GREEN}✔${RESET} $*"; }
warn() { printf "%b\n" "${YELLOW}⚠${RESET} $*"; }
err() { printf "%b\n" "${RED}✖${RESET} $*"; }

log "${BOLD}Hyprland-Dots updater${RESET}"

if ! git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  err "Not inside a git repository."
  exit 1
fi

branch="main"

log "Forcing branch: ${BOLD}${branch}${RESET}"
git checkout -B "$branch" 2>/dev/null || git switch "$branch" 2>/dev/null || true

log "Fetching remote updates..."
git fetch origin "$branch":refs/remotes/origin/"$branch" --tags --quiet

upstream="origin/${branch}"
if ! git show-ref --verify --quiet "refs/remotes/${upstream}"; then
  err "No remote branch '${upstream}' found."
  exit 1
fi

log "Current branch: ${BOLD}${branch}${RESET}"
log "Upstream: ${BOLD}${upstream}${RESET}"

behind_count="$(git rev-list --count "HEAD..${upstream}")"
ahead_count="$(git rev-list --count "${upstream}..HEAD")"

if [[ "$behind_count" -eq 0 ]]; then
  ok "Already up to date with ${upstream}."
  if [[ "$ahead_count" -gt 0 ]]; then
    warn "Local branch is ahead by ${ahead_count} commit(s)."
  fi
  exit 0
fi

warn "Updates available: behind by ${behind_count} commit(s)."
read -r -p "Update now? [y/N] " reply
case "${reply:-}" in
  y|Y|yes|YES)
    log "Pulling latest changes from ${upstream}..."

    stash_created=0
    if [[ -n "$(git status --porcelain)" ]]; then
      stash_message="local changes before update $(date +%Y%m%d-%H%M%S)"
      if ! git stash push --include-untracked -m "$stash_message"; then
        err "Could not save local changes. Update cancelled."
        exit 1
      fi
      stash_created=1
      ok "Local changes saved in git stash."
    fi

    if [[ "$ahead_count" -gt 0 ]]; then
      backup_branch="backup/pre-update-$(date +%Y%m%d-%H%M%S)"
      if git branch "$backup_branch" HEAD >/dev/null 2>&1; then
        warn "Local commits preserved on branch: ${BOLD}${backup_branch}${RESET}"
      fi
    fi

    if ! git reset --hard "${upstream}"; then
      err "Update failed. Restoring local changes..."
      if [[ "$stash_created" -eq 1 ]]; then
        git stash pop || true
      fi
      exit 1
    fi

    if [[ "$stash_created" -eq 1 ]]; then
      if ! git stash pop; then
        err "Conflicts while restoring local changes; they remain in 'git stash list'."
        exit 1
      fi
      ok "Local changes restored."
    fi

    ok "Update complete."
    printf "%b\n" "${DIM}Next: run ./copy.sh to upgrade the Hyprland dotfiles.${RESET}"
    ;;
  *)
    warn "Update cancelled."
    ;;
esac
