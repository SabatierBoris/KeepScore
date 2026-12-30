"""Checks a development build of the app on a connected emulator.

Usage: device_checks.py APK [--full] [--only NAME...]

The short set runs on every pull request that touches the app, and --full adds the slower checks.
A check that fails is retried once, and the report says so. Screenshots, logs and report.md go to
results/.

To add a check, write a function with @check in the section it belongs to. It fails by raising,
usually through `assert`. Use short=True only for what every pull request must prove.
"""
import argparse
import re
import struct
import subprocess
import sys
import time
import xml.etree.ElementTree as ET
from pathlib import Path

APP = "info.sabatier.keepscore.dev"
ACTIVITY = f"{APP}/dev.dioxus.main.MainActivity"
RESULTS = Path("results")
CHECKS = []


def check(short=False):
    def add(function):
        CHECKS.append((function.__name__, function, short))
        return function
    return add


# --- The phone ---

def adb(*arguments):
    done = subprocess.run(["adb", *arguments], capture_output=True, timeout=180)
    return done.stdout.decode(errors="replace") + done.stderr.decode(errors="replace")


def sh(command):
    return adb("shell", command)


def install():
    # Android 17 restarts its services once after the emulator says that it is ready
    wait_until(lambda: "Success" in adb("install", "-r", ARGUMENTS.apk), "the app is installed", 180)


def pid():
    return sh(f"pidof {APP}").strip()


def in_front():
    return APP in sh("dumpsys activity activities | grep -E 'topResumedActivity|mResumedActivity|ResumedActivity:'")


def crashes():
    log = adb("logcat", "-d", "-b", "main,crash,system")
    # The uiautomator tool itself sometimes crashes
    return [line for line in log.splitlines()
            if re.search(r"Fatal signal|FATAL EXCEPTION|panicked at", line) and "UiAutomation" not in line]


def wait_until(condition, what, seconds=15):
    end = time.time() + seconds
    while not (result := condition()):
        assert time.time() < end, f"not after {seconds} s: {what}"
        time.sleep(0.5)
    return result


# --- The screen ---

class Element:
    def __init__(self, node):
        self.text = node.get("text") or ""
        self.name = node.get("content-desc") or self.text
        self.kind = node.get("class", "").rsplit(".", 1)[-1]
        self.clickable = node.get("clickable") == "true"
        self.package = node.get("package")
        self.left, self.top, self.right, self.bottom = map(int, re.findall(r"-?\d+", node.get("bounds")))

    def tap(self, hold_ms=None):
        x, y = (self.left + self.right) // 2, (self.top + self.bottom) // 2
        sh(f"input swipe {x} {y} {x} {y} {hold_ms}" if hold_ms else f"input tap {x} {y}")


def elements():
    """What a screen reader finds on the screen, inside the web view too."""
    text = sh("rm -f /sdcard/ui.xml; uiautomator dump /sdcard/ui.xml >/dev/null; cat /sdcard/ui.xml")
    if "<hierarchy" not in text:
        return []
    xml = text[text.index("<hierarchy"):text.rindex(">") + 1]
    return [Element(node) for node in ET.fromstring(xml).iter("node")]


def find(name):
    return next((element for element in elements() if element.name == name), None)


def see(name, seconds=15):
    return wait_until(lambda: find(name), f"{name!r} on screen", seconds)


def tap(name, hold_ms=None):
    see(name).tap(hold_ms)


def back():
    sh("input keyevent KEYCODE_BACK")


def brightness(x_part, y_part):
    """How bright the screen is there, from 0 to 255. 0.5, 0.5 is the middle."""
    data = subprocess.run(["adb", "exec-out", "screencap"], capture_output=True, timeout=60).stdout
    width, height = struct.unpack("<II", data[:8])
    pixels = len(data) - width * height * 4  # The header is longer on recent versions
    start = pixels + (int(height * y_part) * width + int(width * x_part)) * 4
    return sum(data[start:start + 3]) / 3


def screenshot(name):
    data = subprocess.run(["adb", "exec-out", "screencap", "-p"], capture_output=True, timeout=60).stdout
    (RESULTS / f"{name}.png").write_bytes(data)


# --- The app ---

HOME = "Matches"


def start(page=HOME):
    sh(f"am start -W -n {ACTIVITY}")
    see(page, 30)


def restart(page=HOME):
    sh(f"am force-stop {APP}")
    start(page)


def clear():
    """Forgets every Match, and leaves the app closed."""
    sh(f"pm clear {APP}")


def open_match():
    clear()
    start()
    tap("New Match")
    tap("Start")
    see("Match")


def survives(command, undo, title="Match", home=HOME):
    """Changes the phone's configuration while a Match is open: the page and process must stay."""
    open_match()
    process = pid()
    try:
        sh(command)
        time.sleep(3)
        see(title)
        assert pid() == process, "the app restarted"
        back()
        see(home)
    finally:
        sh(undo)
        time.sleep(2)


# --- Launching ---

@check(short=True)
def launches():
    clear()
    start()


@check(short=True)
def finds_the_match_after_a_forced_stop():
    open_match()
    tap("Player 1: plus 1")
    tap("Player 1: plus 1")
    time.sleep(1)  # At most the last instant may be lost
    restart("Match")
    see("Player 1: 2, type an amount")
    tap("Player 1: plus 1")
    see("+1")  # A new Entry
    see("Player 1: 3, type an amount")
    back()
    see(HOME)


@check()
def launches_repeatedly():
    clear()
    for _ in range(15):
        restart()
        assert not crashes()


@check()
def launches_after_a_fresh_install():
    for _ in range(5):
        adb("uninstall", APP)
        install()
        restart()
        assert not crashes()


# --- Back ---

@check(short=True)
def back_goes_up_then_leaves():
    open_match()
    back()
    see(HOME)
    back()
    wait_until(lambda: not in_front(), "the app is left")
    time.sleep(2)
    assert not crashes()
    start("Match")


@check()
def back_gesture_goes_up_then_leaves():
    if int(sh("getprop ro.build.version.sdk")) < 29:
        return  # No such gesture yet
    overlay = "com.android.internal.systemui.navbar"
    sh(f"cmd overlay enable-exclusive --category {overlay}.gestural")
    try:
        time.sleep(3)
        open_match()
        height = int(re.findall(r"\d+", sh("wm size"))[1])
        gesture = f"input swipe 0 {height // 2} 500 {height // 2} 150"
        sh(gesture)
        see(HOME)
        sh(gesture)
        wait_until(lambda: not in_front(), "the app is left")
        assert not crashes()
    finally:
        sh(f"cmd overlay enable-exclusive --category {overlay}.threebutton")
        time.sleep(3)


# --- Changes to the phone while the app is open ---

@check(short=True)
def survives_dark_mode():
    def everywhere(right):
        # The page, then behind the status bar and the navigation bar
        return all(right(brightness(0.4, y)) for y in (0.8, 0.003, 0.997))
    open_match()
    wait_until(lambda: everywhere(lambda value: value > 200), "light everywhere")
    sh("cmd uimode night yes")
    try:
        see("Match")
        wait_until(lambda: everywhere(lambda value: value < 60), "dark everywhere")
    finally:
        sh("cmd uimode night no")
    wait_until(lambda: everywhere(lambda value: value > 200), "light again")


@check()
def survives_rotation():
    survives("settings put system user_rotation 1", "settings put system user_rotation 0")


@check()
def survives_text_size():
    open_match()
    heading = see("Match")
    sh("settings put system font_scale 1.5")
    try:
        time.sleep(3)
        larger = see("Match")
        assert larger.bottom - larger.top > heading.bottom - heading.top, "the text did not grow"
    finally:
        sh("settings put system font_scale 1.0")
        time.sleep(2)


@check()
def survives_display_size():
    survives("wm density 500", "wm density reset")


@check()
def survives_window_size():
    survives("wm size 1080x1600", "wm size reset")


@check()
def survives_theme_colours():
    # What Android does when the wallpaper or the theme colours change
    def theme(colour):
        return ("settings put secure theme_customization_overlay_packages "
                f"""'{{"android.theme.customization.system_palette":"{colour}","""
                f""""android.theme.customization.accent_color":"{colour}","""
                """"android.theme.customization.color_source":"preset"}'""")
    survives(theme("B3261E"), theme("006D3B"))


@check()
def survives_app_language():
    if int(sh("getprop ro.build.version.sdk")) < 33:
        return  # No language per app yet
    survives(f"cmd locale set-app-locales {APP} --locales fr-FR",
             f"cmd locale set-app-locales {APP} --locales en-US",
             title="Partie", home="Parties")


# --- Leaving and returning ---

@check()
def returns_from_the_background():
    open_match()
    process = pid()
    sh("input keyevent KEYCODE_HOME")
    time.sleep(10)
    sh(f"am start -W -n {ACTIVITY}")
    see("Match")
    assert pid() == process, "the app restarted"


@check()
def restarts_after_android_kills_it():
    open_match()
    sh("input keyevent KEYCODE_HOME")
    time.sleep(3)
    sh(f"am kill {APP}")
    wait_until(lambda: not pid(), "the process is gone")
    start("Match")


@check()
def returns_from_a_locked_screen():
    open_match()
    sh("input keyevent KEYCODE_SLEEP")
    time.sleep(10)
    sh("input keyevent KEYCODE_WAKEUP; wm dismiss-keyguard")
    see("Match")


@check()
def stays_awake_only_on_a_match():
    def awake():
        return "KEEP_SCREEN_ON" in sh(f"dumpsys window windows | grep -A30 '{ACTIVITY}'")
    open_match()
    wait_until(awake, "the screen is kept awake")
    back()
    see(HOME)
    wait_until(lambda: not awake(), "the screen may turn off")


# --- Playing ---

@check(short=True)
def plays_free_scoring():
    open_match()
    tap("Player 1: plus 1")
    tap("Player 1: plus 1")
    see("+2")  # The bubble
    see("Player 1: 2, type an amount")
    tap("Player 2: minus 1")
    see("Player 2: -1, type an amount")
    tap("Player 1: plus 1", hold_ms=800)
    tap("1")
    tap("+10")
    see("+11")
    tap("OK")
    see("Player 1: 13, type an amount")
    tap("Undo")
    see("Player 1: 2, type an amount")


@check(short=True)
def plays_round_scoring():
    open_match()
    tap("Menu")
    tap("Match settings")
    tap("Round scoring")
    back()
    see("Round 1")
    tap("Player 1: plus 1")
    see("Player 1, 1 this Round. Change it")
    see("Player 1: 0, type an amount")
    tap("Next round, 1 of 2 Players have a score")
    see("Round 2")
    see("Player 1: 1, type an amount")
    tap("Undo")
    see("Player 1, 1 this Round. Change it")


@check()
def corrects_an_entry():
    open_match()
    tap("Player 1: plus 1")
    tap("History")
    see("History")
    tap("Player 1 +1 1")
    tap("7")
    tap("OK")
    see("Player 1 +7 7")
    back()
    see("Player 1: 7, type an amount")


@check()
def corrects_a_round():
    open_match()
    tap("Menu")
    tap("Match settings")
    tap("Round scoring")
    back()
    tap("Player 1: plus 1")
    tap("Next round, 1 of 2 Players have a score")
    tap("History")
    tap("Round 1")
    tap("Player 2, no score this Round. Change it")
    tap("7")
    tap("OK")
    tap("Save")
    back()
    see("Player 2: 7, type an amount")


@check()
def deletes_a_match():
    open_match()
    tap("Menu")
    see("Delete Match")
    back()  # Only closes the menu
    see("Player 1: plus 1")
    tap("Menu")
    tap("Delete Match")
    tap("Delete")
    see("No Matches yet")
    restart()
    see("No Matches yet")


# --- Accessibility ---
# Spoken names and touch target sizes go here.


# --- Running ---

def attempt(name, function):
    adb("logcat", "-c")
    error = None
    try:
        function()
        found = crashes()
        assert not found, f"crashed: {found[0].strip()[-160:]}"
    except Exception as raised:  # a broken screen can raise anything
        error = f"{type(raised).__name__}: {raised}"
        screenshot(name)
        (RESULTS / f"{name}.log").write_text(adb("logcat", "-d", "-b", "main,crash,system,events"))
        (RESULTS / f"{name}.txt").write_text("\n".join(
            f"{e.kind} {e.name!r} {e.right - e.left}x{e.bottom - e.top}" for e in elements()))
    return error


def main():
    RESULTS.mkdir(exist_ok=True)
    install()
    # Animations and the lock screen only slow the checks down
    sh("settings put system accelerometer_rotation 0; settings put system screen_off_timeout 1800000")
    android = f"Android {sh('getprop ro.build.version.release').strip()} (API {sh('getprop ro.build.version.sdk').strip()})"
    web_view = re.search(r"Current WebView package.*?: *\((.*)\)", sh("dumpsys webviewupdate"))
    lines = [f"## {android}, WebView {web_view.group(1) if web_view else 'unknown'}", "",
             "| Check | Result | Seconds | Detail |", "| --- | --- | --- | --- |"]
    failed = []
    began = time.time()
    for name, function, short in CHECKS:
        if ARGUMENTS.only and name not in ARGUMENTS.only or not (short or ARGUMENTS.full or ARGUMENTS.only):
            continue
        check_began = time.time()
        first = attempt(name, function)
        second = attempt(name, function) if first else None
        if second:
            result, detail = "**FAIL**", second
            failed.append(name)
            print(f"::error::{android}: {name} failed twice: {second}")
        elif first:
            result, detail = "passed on retry", first
            print(f"::warning::{android}: {name} failed once, then passed: {first}")
        else:
            result, detail = "pass", ""
        seconds = round(time.time() - check_began)
        print(f"{result:16} {seconds:4} s  {name}", flush=True)
        detail = detail.replace("|", "/").replace("\n", " ")
        lines.append(f"| {name.replace('_', ' ')} | {result} | {seconds} | {detail} |")
    lines += ["", f"Total: {round(time.time() - began)} s"]
    (RESULTS / "report.md").write_text("\n".join(lines) + "\n")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("apk")
    parser.add_argument("--full", action="store_true")
    parser.add_argument("--only", nargs="+", metavar="NAME")
    ARGUMENTS = parser.parse_args()
    main()
