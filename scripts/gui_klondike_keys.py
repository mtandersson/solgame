#!/usr/bin/env python3
"""Drive the real Solgame window (Klondike, draw 1) with the keyboard from a
headless replay, then press F11 to save the deal.

Usage: gui_klondike_keys.py SEED REPLAY_FILE COUNT OUT_TOKENS
The headless `solgame-play` is the oracle for column lengths; the first COUNT
tokens of REPLAY_FILE are played and written to OUT_TOKENS for the comparison
test (tests/gui_e2e_klondike.rs). Needs DISPLAY, python-xlib and the built
`solgame` and `solgame-play` binaries (cargo build -p solgame-app).
Run with XDG_DATA_HOME/XDG_CONFIG_HOME pointing at a scratch directory.
"""
import atexit, os, subprocess, sys, time
from Xlib import X, XK, display
from Xlib.ext import xtest

seed, replay, count, out = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4]
tokens = open(replay).read().split()[:count]
open(out, "w").write(" ".join(tokens))
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
bins = os.environ.get("SOLGAME_BIN_DIR", os.path.join(root, "target/debug"))

shots = os.environ.get("GUI_SHOTS")
if shots:
    os.makedirs(shots, exist_ok=True)
d = display.Display()

def key(name, shift=False):
    code = d.keysym_to_keycode(XK.string_to_keysym(name))
    if shift:
        xtest.fake_input(d, X.KeyPress, d.keysym_to_keycode(XK.string_to_keysym("Shift_L")))
    xtest.fake_input(d, X.KeyPress, code)
    xtest.fake_input(d, X.KeyRelease, code)
    if shift:
        xtest.fake_input(d, X.KeyRelease, d.keysym_to_keycode(XK.string_to_keysym("Shift_L")))
    d.sync()
    time.sleep(0.25)

oracle = subprocess.Popen([os.path.join(bins, "solgame-play"), "--seed", seed],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)

atexit.register(lambda: oracle.kill())


def ask(line):
    """Send a command, return the board lines printed after it."""
    oracle.stdin.write(line + "\n")
    oracle.stdin.flush()
    return read_board()

def read_board():
    """Read one board (header, stock, foundations, columns 1-7) from the oracle."""
    lines = []
    while True:
        l = oracle.stdout.readline().rstrip("\n")
        if not l:
            raise SystemExit("solgame-play ended unexpectedly")
        if l.startswith("Rejected") or l.startswith("Error") or l.startswith("Unknown"):
            raise SystemExit(f"oracle rejected the replay: {l}")
        lines.append(l)
        if l.startswith("7:"):
            return lines

def column_lengths(lines):
    return {int(l.split(":")[0]): len(l.split(":")[1].split()) for l in lines if l[:2] in [f"{i}:" for i in range(1, 8)]}

# Focus order: stock, waste, 4 foundations (C D H S), 7 columns.
ORD = {"S": 0, "W": 1, "C": 2, "D": 3, "H": 4}
focus = 0

def pile_ord(p):
    if p in ORD and p != "S":
        return ORD[p]
    if p == "S":  # spades foundation
        return 5
    return 5 + int(p)

def goto(n):
    global focus
    steps = (n - focus) % 13
    for _ in range(steps):
        key("Tab")
    focus = n

# Wait for the window to take focus, discard the greeting + first board.
time.sleep(1)
oracle.stdout.readline()  # help line
board = column_lengths(read_board())
for n, token in enumerate(tokens):
    if token == "D":
        key("d")
        board = column_lengths(ask("D"))
        continue
    src, dst = token.split(">")
    src_pile, _, pos = src.partition(".")
    lens = board
    goto(pile_ord(src_pile))
    if pos:
        for _ in range(lens[int(src_pile)] - int(pos)):
            key("Up")
    key("Return")
    goto(pile_ord(dst))
    key("Return")
    board = column_lengths(ask(token))
    if shots:
        subprocess.run(["import", "-window", "root", f"{shots}/{n:02d}.png"])
key("F11")
key("F11")  # confirm
time.sleep(1)
oracle.stdin.write("quit\n")
oracle.stdin.flush()
