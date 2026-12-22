#!/usr/bin/env python3
"""Runs a console program on Windows so that it can be asked to stop (E22 M1 T5, for
packaging/try-archive.sh):

    run-console.py <stop file> <program> [argument...]

Windows has no signals: a console's program is asked by a console event, and Git Bash's `kill`
hides what became of it, for its own exit code covers the program's. So this starts the program in
a process group of its own and, once the stop file exists, sends the group Ctrl-Break, the server's
prompt stop, as SIGTERM is elsewhere. It exits with the program's exit code, or with 1 after it had
to kill a program that did not stop in time.
"""

import ctypes
import signal
import subprocess
import sys
import time
from pathlib import Path

PATIENCE = 25  # seconds; try-archive.sh waits a little longer


def main():
    stop, name, *arguments = sys.argv[1:]
    # The event needs a console that this and the program share: a new one where a service or a
    # terminal of Git Bash gave none, and no change (an error) where there is one.
    ctypes.WinDLL("kernel32").AllocConsole()
    program = subprocess.Popen(
        # Windows' own form of the path: Git Bash's has slashes, which not every call takes.
        [str(Path(name).resolve()), *arguments],
        stdout=sys.stdout,
        stderr=sys.stderr,
        creationflags=subprocess.CREATE_NEW_PROCESS_GROUP,
    )
    try:
        while (code := program.poll()) is None and not Path(stop).exists():
            time.sleep(0.05)
        if code is None:
            program.send_signal(signal.CTRL_BREAK_EVENT)
            code = program.wait(PATIENCE)
        return code
    except (OSError, subprocess.TimeoutExpired) as error:
        print(f"run-console: {name} does not stop by Ctrl-Break, killed: {error}", file=sys.stderr)
        return 1
    finally:
        program.kill()


if __name__ == "__main__":
    sys.exit(main())
