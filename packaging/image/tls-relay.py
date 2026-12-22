#!/usr/bin/env python3
"""A plain port of this machine that leads to a TLS one (E22 M3, try-compose.sh): the headless
client speaks `ws://` alone.

    packaging/image/tls-relay.py <authority's certificate> <host> <port>

It listens on a free port of loopback and prints it, checks the host's certificate and its name
against the authority given and no other, and runs until it is stopped.
"""

import asyncio
import ssl
import sys


async def copy(reader, writer):
    """Passes on what comes, then the end."""
    try:
        while data := await reader.read(65536):
            writer.write(data)
            await writer.drain()
    except (ConnectionError, ssl.SSLError):
        pass
    finally:
        writer.close()


async def main(authority, host, port):
    context = ssl.create_default_context(cafile=authority)

    async def relay(reader, writer):
        try:
            far = await asyncio.open_connection(host, port, ssl=context, server_hostname=host)
        except OSError as error:
            print(f"tls-relay: {host}:{port}: {error}", file=sys.stderr)
            writer.close()
            return
        await asyncio.gather(copy(reader, far[1]), copy(far[0], writer))

    server = await asyncio.start_server(relay, "127.0.0.1", 0)
    print(server.sockets[0].getsockname()[1], flush=True)
    await server.serve_forever()


if __name__ == "__main__":
    if len(sys.argv) != 4:
        sys.exit("usage: packaging/image/tls-relay.py <authority's certificate> <host> <port>")
    try:
        asyncio.run(main(sys.argv[1], sys.argv[2], int(sys.argv[3])))
    except KeyboardInterrupt:
        pass
