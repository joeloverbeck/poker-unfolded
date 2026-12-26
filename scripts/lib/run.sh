# shellcheck shell=bash
# What the scripts beside this folder share. Each sources it once it stands in its checkout.

# says_its_run NAME: says what the script NAME runs on, and has it say at its end how it ended and
# how long it took. So a log tells by itself which commit passed, and in which worktree. Of the
# worktree it gives the folder's name alone, because logs are quoted in public. The script sets
# run_passed=true as the last thing it does. A script with an EXIT trap of its own starts that with
# says_its_end.
says_its_run() {
    local changed
    changed=$(git status --porcelain --untracked-files=all | wc -l)
    run_name=$1 run_passed=false
    printf '%s: on %s with %s changed files, in the folder %s, at %s\n' "$run_name" \
        "$(git rev-parse HEAD)" "$changed" "${PWD##*/}" "$(date -u '+%Y-%m-%d %H:%M:%S UTC')"
    trap says_its_end EXIT
}
says_its_end() {
    local status=$? how
    if [[ $run_passed == true ]]; then
        how=passed
    elif ((status > 0)); then
        how="failed with status $status"
    else
        # A signal leaves the status of the last command before it here, which is mostly 0.
        how='stopped before its end'
    fi
    printf '%s: %s after %s s\n' "$run_name" "$how" "$SECONDS"
}

# take_native_turn: waits until no other run opens windows, and keeps the turn until the script
# ends. A script calls it after says_its_run, and before a time limit starts, so that the limit
# counts playing and not waiting. A server that a build starts, such as sccache's, would keep the
# turn for as long as it runs. So whatever the script starts gets this handle closed:
# {native_turn}>&-
take_native_turn() {
    # window/tests/native/desk.rs takes the same file when somebody starts the test by hand. Cuba
    # Libre Unfolded's native runs take it too, because both games' windows do not fit on the
    # graphics card. A new name or place has to change in all three.
    local file=${XDG_RUNTIME_DIR-/tmp}/poker-window-native.lock began=$SECONDS
    exec {native_turn}>> "$file"
    if ! flock --nonblock "$native_turn"; then
        echo "$run_name: another native run holds $file: waiting for it" >&2
        flock "$native_turn"
        echo "$run_name: the turn came after $((SECONDS - began)) s" >&2
    fi
    # The test would otherwise wait for this script to end.
    export POKER_WINDOW_TURN_HELD=yes
}
