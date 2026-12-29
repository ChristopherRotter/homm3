#!/usr/bin/env python3
"""A slow wire for the runners (E24 M8 T7e, *provisional*): takes connections on 127.0.0.1:<listen>
and carries each to 127.0.0.1:<to>, at most <up> bytes a second there and <down> back, so that a
still shows a transfer on its way; since E24 L7 each byte <way> ms on its way, there and back alike
(0), as a far server's.

  slow_wire.py <listen> <to> <up> <down> [<way>]
"""

import queue
import socket
import sys
import threading
import time

# The most carried at once: a tenth of a second's bytes.
STEPS = 10


def carry(come, go, rate, way):
    """What `come` gives carried to `go` until it ends, `rate` bytes a second at most, each `way`
    seconds on its way."""
    step = max(1, rate // STEPS)
    under_way = queue.Queue()

    def arrive():
        """What is on its way given to `go` as its time comes."""
        try:
            while (sent := under_way.get()) is not None:
                at, data = sent
                time.sleep(max(0.0, at - time.monotonic()))
                go.sendall(data)
        except OSError:
            pass

    arriving = threading.Thread(target=arrive, daemon=True)
    arriving.start()
    try:
        while data := come.recv(step):
            under_way.put((time.monotonic() + way, data))
            time.sleep(len(data) / rate)
    except OSError:
        pass
    under_way.put(None)
    arriving.join()
    for end in (come, go):
        try:
            end.shutdown(socket.SHUT_RDWR)
        except OSError:
            pass


def main():
    listen, to, up, down = (int(a) for a in sys.argv[1:5])
    way = int(sys.argv[5]) / 1000 if len(sys.argv) > 5 else 0.0
    with socket.create_server(("127.0.0.1", listen)) as server:
        while True:
            client, _ = server.accept()
            far = socket.create_connection(("127.0.0.1", to))
            for ends in ((client, far, up), (far, client, down)):
                threading.Thread(target=carry, args=(*ends, way), daemon=True).start()


if __name__ == "__main__":
    main()
