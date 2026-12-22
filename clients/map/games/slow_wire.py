#!/usr/bin/env python3
"""A slow wire for the runners (E24 M8 T7e, *provisional*): takes connections on 127.0.0.1:<listen>
and carries each to 127.0.0.1:<to>, at most <up> bytes a second there and <down> back, so that a
still shows a transfer on its way.

  slow_wire.py <listen> <to> <up> <down>
"""

import socket
import sys
import threading
import time

# The most carried at once: a tenth of a second's bytes.
STEPS = 10


def carry(come, go, rate):
    """What `come` gives carried to `go` until it ends, `rate` bytes a second at most."""
    step = max(1, rate // STEPS)
    try:
        while data := come.recv(step):
            go.sendall(data)
            time.sleep(len(data) / rate)
    except OSError:
        pass
    for end in (come, go):
        try:
            end.shutdown(socket.SHUT_RDWR)
        except OSError:
            pass


def main():
    listen, to, up, down = (int(a) for a in sys.argv[1:5])
    with socket.create_server(("127.0.0.1", listen)) as server:
        while True:
            client, _ = server.accept()
            far = socket.create_connection(("127.0.0.1", to))
            for ends in ((client, far, up), (far, client, down)):
                threading.Thread(target=carry, args=ends, daemon=True).start()


if __name__ == "__main__":
    main()
