"""The queues of the machine (slot, rec, play): tickets and slots are files under <root>/queue/<name>/, each held by
flock while its job lives, so a job that dies in any way leaves the queue by itself.

First come, first served, with two exceptions. The integrator's worktree (PAR_FIRST) goes before the others, but never
twice in a row while another waits. And while jobs of two kinds wait (builds: short, long), one slot runs each kind:
neither a row of checks nor a row of release builds can hold up the other.
"""
import fcntl
import glob
import json
import os
import signal
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FIRST = os.environ.get("PAR_FIRST", "int")
HELD = []  # the slot this process holds: a lock goes with its file object, so it must outlive the Queue


def hold(path):
    """The file, locked by this process; None if another process holds it. Children do not inherit the lock."""
    f = open(path, "a+", encoding="utf-8")
    try:
        fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
        return f
    except BlockingIOError:
        f.close()
        return None


def read(path):
    try:
        with open(path, encoding="utf-8") as f:
            return json.load(f)
    except (OSError, ValueError):
        return {}


def write(f, job):
    f.truncate(0)
    f.write(json.dumps(job))
    f.flush()


class Queue:
    def __init__(self, name, slots):
        if not os.path.exists(os.path.join(ROOT, "config")):
            sys.exit("run the copy in <root>/bin (scripts/parallel/setup makes it)")
        self.dir = os.path.join(ROOT, "queue", name)
        os.makedirs(self.dir, exist_ok=True)
        self.slots = [os.path.join(self.dir, f"slot{i}") for i in range(slots)]

    def __enter__(self):
        """Every look at tickets and slots is made under the queue's own lock."""
        self.lock = open(os.path.join(self.dir, "lock"), "a", encoding="utf-8")
        fcntl.flock(self.lock, fcntl.LOCK_EX)

    def __exit__(self, *_):
        self.lock.close()

    def waiting(self):
        """The living tickets, oldest first."""
        jobs = []
        for path in sorted(glob.glob(os.path.join(self.dir, "ticket.*"))):
            dead = hold(path)
            if dead:
                os.unlink(path)
                dead.close()
            else:
                jobs.append(read(path) | {"ticket": path})
        return jobs

    def running(self):
        """What each slot runs, None for a free one."""
        jobs = []
        for path in self.slots:
            free = hold(path)
            jobs.append(None if free else read(path))
            if free:
                free.close()
        return jobs

    def turn(self, ticket, job):
        """The slot that is this job's now, or None."""
        waiting, running = self.waiting(), self.running()
        row = [w for w in waiting if w["kind"] == job["kind"]]
        last = os.path.join(self.dir, f"last.{job['kind']}")
        first_again = read(last).get("wt") == FIRST
        head = next((w for w in row if (w["wt"] == FIRST) != first_again), row[0])
        busy = [r["kind"] for r in running if r]
        both_wait = len(row) < len(waiting)
        if head["ticket"] != ticket or None not in running or (both_wait and job["kind"] in busy):
            return None
        slot = running.index(None)
        HELD.append(hold(self.slots[slot]))
        write(HELD[-1], job | {"since": time.time()})
        with open(last, "a", encoding="utf-8") as f:
            write(f, job)
        os.unlink(ticket)
        return slot, not busy and len(waiting) == 1

    def take(self, kind, command):
        """Waits for a slot; (its number, whether the job is alone). The slot is held until this process ends."""
        job = {"kind": kind, "wt": os.environ.get("PAR_WT", "-"), "since": time.time(), "cmd": " ".join(command)[:300]}
        with self:
            ticket = os.path.join(self.dir, f"ticket.{time.time_ns()}")
            mine = hold(ticket)
            write(mine, job)
        while True:
            with self:
                got = self.turn(ticket, job)
            if got:
                mine.close()
                return got
            time.sleep(1)


def run(command, **env):
    """Runs the command and passes a stop signal on to it; its exit code."""
    child = subprocess.Popen(command, env=os.environ | env)
    for sig in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
        if signal.getsignal(sig) != signal.SIG_IGN:
            signal.signal(sig, lambda s, _: child.send_signal(s))
    code = child.wait()
    return code if code >= 0 else 128 - code


def limited(seconds, command, nice, **env):
    """`run` with a time limit for the whole process group."""
    code = run(["nice", "-n", str(nice), "timeout", "--signal=TERM", "--kill-after=20", str(seconds), *command], **env)
    if code == 124:
        print(f"{os.path.basename(sys.argv[0])}: ended after its time limit of {seconds} s", file=sys.stderr)
    return code
