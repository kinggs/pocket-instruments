# Sourced by ci-load.sh and selftest.sh: how Rack is run headless on each of Rack's platforms
# (issue 247). Not run on its own. SPDX-License-Identifier: MIT
#
# The Rack app folder is what Rack Free's download leaves: on Linux the folder holding `Rack`,
# on Windows the folder holding `Rack.exe`, on macOS the `.app` bundle.

# rack_binary <platform> <Rack app folder>: the program, as a path.
rack_binary() {
    case $1 in
    lin-x64) echo "$2/Rack" ;;
    win-x64) echo "$2/Rack.exe" ;;
    mac-*) echo "$2/Contents/MacOS/Rack" ;;
    *) return 2 ;;
    esac
}

# rack_tmpdir: a throwaway folder. Under MSYS2 its name is given as Windows spells it
# (C:/...), which both the shell's tools and Rack.exe read.
rack_tmpdir() {
    rack_tmp=$(mktemp -d)
    if command -v cygpath >/dev/null 2>&1; then cygpath -m "$rack_tmp"; else echo "$rack_tmp"; fi
}

# rack_nowhere <command...>: with no desktop to reach. A headless Rack still asks "Rack crashed during
# the last session" through zenity, on whatever display it inherits, when the log of the run before
# has no END (adapters/standalone.cpp); so the log goes first too. End Rack by its newline, never by
# a signal: SIGINT leaves the log without its END (2026-12-30: seven such prompts on Kenny's desktop).
rack_nowhere() {
    env -u DISPLAY -u WAYLAND_DISPLAY -u HYPRLAND_INSTANCE_SIGNATURE "$@"
}

# rack_headless <platform> <Rack app folder> <user folder> <seconds>: Rack with no window, in
# that user folder, for that long; its status is Rack's. A headless Rack exits at once if its
# stdin is at end of file, so stdin is held open and a newline ends the run. What Rack prints
# is kept in <user folder>/stdout.txt; its log is <user folder>/log.txt. RACK_RUN, if set, goes before
# Rack's own command: `RACK_RUN="perf record -e cycles:u -c 200000 -o <out> -- taskset -c 2"` (Linux).
# mac-x64 runs the app's Intel half, which on an Apple silicon machine is Rosetta's to run.
rack_headless() {
    case $1 in
    lin-x64 | win-x64)
        rm -f "$3/log.txt"
        (cd "$2" && (
            sleep "$4"
            echo
        ) | rack_nowhere ${RACK_RUN:-} "$(rack_binary "$1" .)" -h -u "$3" >"$3/stdout.txt" 2>&1)
        ;;
    mac-x64)
        (
            sleep "$4"
            echo
        ) | arch -x86_64 "$(rack_binary "$1" "$2")" -h -u "$3" >"$3/stdout.txt" 2>&1
        ;;
    mac-arm64)
        (
            sleep "$4"
            echo
        ) | arch -arm64 "$(rack_binary "$1" "$2")" -h -u "$3" >"$3/stdout.txt" 2>&1
        ;;
    *) return 2 ;;
    esac
}
