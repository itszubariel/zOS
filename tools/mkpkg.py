#!/usr/bin/env python3
import hashlib
import json
import math
import os
import struct
import sys
from datetime import date

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives import serialization

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "site", "public", "pkg")
BIN = os.path.join(ROOT, "user", "bin")
KEY = os.environ.get("ZOS_PKG_KEY", os.path.expanduser("~/.config/zos/pkg-signing.key"))
RATE = 16000

PROGRAMS = [
    ("primes", "Print the primes up to a limit with a sieve. Try: primes 200"),
    ("grep", "Search files or standard input for text. Flags: -i ignore case, -n line numbers"),
    ("rev", "Reverse every line of a file or of standard input"),
    ("life", "Conway's Game of Life: a glider, a blinker and a block on a small torus"),
    ("mandel", "An ASCII Mandelbrot set drawn with fixed-point maths"),
    ("guess", "A number guessing game: 1 to 100, seven tries"),
]

NOTES = {"C": 261.63, "D": 293.66, "E": 329.63, "F": 349.23, "G": 392.0, "A": 440.0, "B": 493.88, "c": 523.25, "d": 587.33, "e": 659.25, "g": 783.99}


def wav(seq):
    pcm = bytearray()
    for name, ms in seq:
        n = int(RATE * ms / 1000)
        for i in range(n):
            if name == "-":
                s = 0.0
            else:
                f = NOTES[name]
                t = i / RATE
                env = min(1.0, i / (RATE * 0.01)) * min(1.0, (n - i) / (RATE * 0.06))
                s = (math.sin(2 * math.pi * f * t) * 0.7 + math.sin(2 * math.pi * f * 2 * t) * 0.15) * env * 0.5
            pcm += struct.pack("<h", int(s * 32767))
    head = b"RIFF" + struct.pack("<I", 36 + len(pcm)) + b"WAVEfmt " + struct.pack("<IHHIIHH", 16, 1, 1, RATE, RATE * 2, 2, 16)
    return head + b"data" + struct.pack("<I", len(pcm)) + bytes(pcm)


MUSIC = {
    "arpeggio.wav": [("C", 180), ("E", 180), ("G", 180), ("c", 180), ("G", 180), ("E", 180), ("C", 360)],
    "lullaby.wav": [("E", 300), ("E", 300), ("G", 600), ("E", 300), ("E", 300), ("G", 600), ("E", 300), ("G", 300), ("c", 450), ("B", 150), ("A", 300), ("A", 300), ("G", 600)],
    "fanfare.wav": [("C", 150), ("-", 40), ("C", 150), ("-", 40), ("C", 150), ("-", 40), ("F", 500), ("A", 250), ("c", 700)],
}

CHEATSHEET = """zOS cheat sheet
===============

Desktop
  Ctrl+Alt+T          new terminal
  Ctrl+Alt+C          calculator
  Ctrl+Alt+S          settings
  Ctrl+Alt+K          clock
  Alt+Tab             switch windows
  Alt+F4              close the window
  Alt+Space           launcher
  double-click title  maximize or restore
  drag bottom-right   resize a window

Notes
  Ctrl+S              save

Terminal
  help                every built-in command
  ls cd cat mkdir rm mv cp tree
  echo hi > file      write a file (>> appends)
  edit file           open it in Notes
  view file           open it in the Viewer
  zfetch              system information
  theme dark|light    switch theme
  sync                write the filesystem to disk
  run prog | prog     start a program from /bin
  ps  kill <pid>      list and stop programs

Network
  ifconfig  ping  nslookup
  curl <url>  wget <url>
  browse <url>        open the web browser
  update  motd        ask zosrs.com for the latest version and a tip

Packages
  pkg list            what is available
  pkg install <name>  install it
  pkg remove <name>   delete it again
"""

PACKAGES = []


TEXTKIT = """textkit
=======

This package only exists to pull in two programs:
  grep    search files or standard input (grep -in word file)
  rev     reverse every line

Try:  echo hello | rev
"""

TOYS = """toys
====

This package pulls in three small programs:
  guess   a number guessing game
  life    Conway's Game of Life
  mandel  an ASCII Mandelbrot set

Run them by typing their names.
"""


def signing_key():
    if not os.path.exists(KEY):
        sys.exit("no signing key at %s (create one with: python3 tools/mkpkg.py --genkey)" % KEY)
    with open(KEY) as fh:
        return Ed25519PrivateKey.from_private_bytes(bytes.fromhex(fh.read().strip()))


def public_hex(key):
    return key.public_key().public_bytes(serialization.Encoding.Raw, serialization.PublicFormat.Raw).hex()


def genkey():
    if os.path.exists(KEY):
        sys.exit("%s already exists, not overwriting it" % KEY)
    os.makedirs(os.path.dirname(KEY), exist_ok=True)
    key = Ed25519PrivateKey.generate()
    seed = key.private_bytes(serialization.Encoding.Raw, serialization.PrivateFormat.Raw, serialization.NoEncryption())
    fd = os.open(KEY, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    os.write(fd, (seed.hex() + "\n").encode())
    os.close(fd)
    print("public key: " + public_hex(key))


def add(name, version, kind, desc, files, depends=()):
    out = []
    for dest, data in files:
        rel = "files/%s/%s" % (name, os.path.basename(dest))
        full = os.path.join(OUT, rel)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "wb") as fh:
            fh.write(data)
        out.append({"path": rel, "dest": dest, "size": len(data), "sha256": hashlib.sha256(data).hexdigest()})
    entry = {"name": name, "version": version, "kind": kind, "desc": desc, "files": out}
    if depends:
        entry["depends"] = list(depends)
    PACKAGES.append(entry)


def main():
    if "--genkey" in sys.argv:
        return genkey()
    if "--pubkey" in sys.argv:
        return print(public_hex(signing_key()))
    key = signing_key()
    for name, _ in PROGRAMS:
        if not os.path.exists(os.path.join(BIN, name)):
            sys.exit("missing user/bin/%s: run ./build.sh build first" % name)
    files_dir = os.path.join(OUT, "files")
    if os.path.isdir(files_dir):
        for d, _, fs in os.walk(files_dir):
            for f in fs:
                os.remove(os.path.join(d, f))
    for name, desc in PROGRAMS:
        with open(os.path.join(BIN, name), "rb") as fh:
            add(name, "1.0", "program", desc, [("/bin/" + name, fh.read())])
    add("music-pack", "1.0", "sounds", "Three short tunes for the Player app: arpeggio, lullaby and fanfare", [("/home/guest/Music/" + n, wav(s)) for n, s in sorted(MUSIC.items())])
    add("cheatsheet", "1.0", "document", "Keyboard shortcuts and commands on one page, saved to your home folder", [("/home/guest/cheatsheet.txt", CHEATSHEET.encode())])
    add("textkit", "1.0", "bundle", "Installs grep and rev together, with a short note on both", [("/home/guest/textkit.txt", TEXTKIT.encode())], ["grep", "rev"])
    add("toys", "1.0", "bundle", "Installs guess, life and mandel together", [("/home/guest/toys.txt", TOYS.encode())], ["guess", "life", "mandel"])
    PACKAGES.sort(key=lambda p: p["name"])
    index = {"format": 1, "updated": date.today().isoformat(), "packages": PACKAGES}
    path = os.path.join(OUT, "index.json")
    with open(path, "w") as fh:
        json.dump(index, fh, indent=1)
        fh.write("\n")
    with open(path, "rb") as fh:
        body = fh.read()
    with open(path + ".sig", "w") as fh:
        fh.write(key.sign(body).hex() + "\n")
    print("signed with public key " + public_hex(key))
    print("%d packages, %d files" % (len(PACKAGES), sum(len(p["files"]) for p in PACKAGES)))


main()
