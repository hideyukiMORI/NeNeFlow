"""Reject a public push containing private mailbox metadata."""
import subprocess
import sys


def private(address):
    local, separator, domain = address.partition(b"@")
    return bool(local and separator and domain == b"users.noreply.github.com")


def check(oid):
    history = subprocess.check_output(
        ["git", "log", "--format=%H%x00%ae%x00%ce", oid, "--"]
    )
    for line in history.splitlines():
        commit, author, committer = line.split(b"\0")
        if not private(author) or not (private(committer) or committer == b"noreply@github.com"):
            raise SystemExit(f"GIT-003: use a GitHub private email ({commit[:12].decode()})")


if __name__ == "__main__":
    for ref in sys.stdin.buffer:
        _, local_oid, _, _ = ref.split()
        if local_oid.strip(b"0"):
            check(local_oid.decode("ascii"))
