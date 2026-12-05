#!/usr/bin/env bash
# tmux for testing: a separate server (-L tomes-test) with no configuration,
# so tests never touch the tmux server you work in. TOMES_TMUX_SOCKET gives
# it another name, so several of these can run at once (one per worktree).
#
#   scripts/tmux-test.sh new-session -d -s t -x 100 -y 30 "TOMES_NO_QUERY=1 target/release/tomes …"
#   scripts/tmux-test.sh send-keys -t t ']' ']'
#   scripts/tmux-test.sh capture-pane -p -t t
#   scripts/tmux-test.sh kill-server
exec env -u TMUX -u TMUX_PANE tmux -L "${TOMES_TMUX_SOCKET:-tomes-test}" -f /dev/null "$@"
