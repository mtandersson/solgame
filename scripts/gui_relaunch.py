#!/usr/bin/env python3
"""Two-process check for #488: quit the real Solgame window, start it again.

Usage: gui_relaunch.py            (needs DISPLAY, python-xlib, a built `solgame`)
For each quit path (window close button, Ctrl+Q) it opens Double Klondike from
the opening picker and then

  * plays a move, quits and checks that the deal and the last-game record were
    written (relaunching shows "Saved deal resumed." - see GUI_SHOTS PNGs);
  * quits again with no move and checks that the relaunch preselects Double
    Klondike in the picker (the PNG shows "Current: Double Klondike").

Files are asserted; the screenshots are for a person (set GUI_SHOTS=dir).
Uses a scratch XDG_DATA_HOME/XDG_CONFIG_HOME, never the real profile.
"""
import os, shutil, subprocess, sys, tempfile, time
from Xlib import X, XK, display
from Xlib.ext import xtest
from Xlib.protocol import event

root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
binary = os.path.join(os.environ.get("SOLGAME_BIN_DIR", os.path.join(root, "target/debug")), "solgame")
shots = os.environ.get("GUI_SHOTS")
if shots:
    os.makedirs(shots, exist_ok=True)
d = display.Display()


def key(name, ctrl=False):
    code = d.keysym_to_keycode(XK.string_to_keysym(name))
    ctl = d.keysym_to_keycode(XK.string_to_keysym("Control_L"))
    if ctrl:
        xtest.fake_input(d, X.KeyPress, ctl); d.sync(); time.sleep(0.3)
    xtest.fake_input(d, X.KeyPress, code); d.sync(); time.sleep(0.2)
    xtest.fake_input(d, X.KeyRelease, code)
    if ctrl:
        d.sync(); time.sleep(0.2); xtest.fake_input(d, X.KeyRelease, ctl)
    d.sync(); time.sleep(0.35)


def click(x, y):
    xtest.fake_input(d, X.MotionNotify, x=x, y=y); d.sync(); time.sleep(0.2)
    xtest.fake_input(d, X.ButtonPress, 1); d.sync(); time.sleep(0.1)
    xtest.fake_input(d, X.ButtonRelease, 1); d.sync(); time.sleep(0.5)


def find():
    def walk(w):
        try:
            cls = w.get_wm_class()
            if cls and "olgame" in "".join(cls):
                return w
        except Exception:
            pass
        for c in w.query_tree().children:
            if (r := walk(c)):
                return r
    return walk(d.screen().root)


def shot(name):
    if shots:
        subprocess.run(["import", "-window", "root", os.path.join(shots, name + ".png")], check=False)


def launch(env):
    p = subprocess.Popen([binary], env=env)
    for _ in range(100):
        time.sleep(0.2)
        if find():
            break
    time.sleep(1.5)
    d.screen().root.warp_pointer(500, 300); d.sync(); time.sleep(0.3)
    return p


def quit_via(p, how):
    if how == "close":
        w = find()
        assert w, "no Solgame window to close"
        ev = event.ClientMessage(window=w, client_type=d.intern_atom("WM_PROTOCOLS"),
                                 data=(32, [d.intern_atom("WM_DELETE_WINDOW"), X.CurrentTime, 0, 0, 0]))
        w.send_event(ev, event_mask=X.NoEventMask); d.sync()
    else:
        key("q", ctrl=True)
    try:
        p.wait(10)
    except subprocess.TimeoutExpired:
        p.kill()
        check(False, f"{how}: the app did not exit")


def check(cond, message):
    print(("ok   " if cond else "FAIL ") + message)
    if not cond:
        check.failed = True


check.failed = False
VARIANT = "double-klondike"
for how in ("close", "ctrlq"):
    scratch = tempfile.mkdtemp(prefix="solgame-relaunch-")
    env = dict(os.environ, XDG_DATA_HOME=scratch + "/data", XDG_CONFIG_HOME=scratch + "/config")
    config, saves = scratch + "/config/solgame", scratch + "/data/solgame/saves"
    p = launch(env)
    key("F3")
    for ch in "double klondike":
        key({" ": "space"}.get(ch, ch))
    key("Return")  # open the game; a second Return would play the stock
    time.sleep(1)
    click(70, 170)  # draw from the stock (top left at the default window size): one move
    quit_via(p, how)
    check(os.path.exists(saves + "/double-klondike.bin"), f"{how}: played deal is saved")
    check(os.path.exists(config + "/last-game"), f"{how}: last-game record is written")
    p = launch(env); shot(f"{how}-played-relaunch"); quit_via(p, how)
    # Remove the deal and record: this is what a zero-move or finished deal leaves.
    os.remove(saves + "/double-klondike.bin")
    if os.path.exists(config + "/last-game"):
        os.remove(config + "/last-game")
    p = launch(env); shot(f"{how}-no-deal-relaunch")
    lines = open(config + "/recent-games.conf").read().splitlines()  # header, newest first
    check(lines[:1] == ["solgame-recent-v1"] and lines[1:2] == [VARIANT],
          f"{how}: recent list still starts with Double Klondike")
    quit_via(p, how)
    shutil.rmtree(scratch, ignore_errors=True)  # kept on a crash, for inspection
sys.exit(1 if check.failed else 0)
