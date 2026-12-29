"""PROTOTYPE. Runs the checklist of the ticket on a connected emulator or phone.

Usage: device_checks.py VARIANT APK [GROUP]. Without a group, runs them all. Writes results/report.md, screenshots and logs.
It records what happens; a failed check is a finding, so it never fails the build.
"""
import re
import subprocess
import sys
import time
import xml.etree.ElementTree as ET
from pathlib import Path

variant, apk = sys.argv[1:3]
only = sys.argv[3] if len(sys.argv) > 3 else None
GROUPS = {
    "launch": ["First launch", "Cold starts"],
    "install": ["Fresh install starts"],
    "back": ["Back button", "Back gesture", "Back leaves app without crash"],
    "config": ["Rotation", "Dark mode toggle", "Font size change", "Display size change", "Window resize",
               "Theme colour change", "Language change"],
    "data": ["Restore after force stop", "Restore after background kill", "Background and return",
             "Screen off and on", "Screen stays awake", "Text entry"],
}
APP = f"dev.keepscore.prototype.{variant}"
ACTIVITY = f"{APP}/dev.dioxus.main.MainActivity"
OUT = Path("results")
OUT.mkdir(exist_ok=True)
rows = []


def adb(*args, check=False):
    done = subprocess.run(["adb", *args], capture_output=True, timeout=120)
    if check and done.returncode:
        raise RuntimeError(done.stderr.decode(errors="replace"))
    return done.stdout.decode(errors="replace")


def sh(command):
    return adb("shell", command)


def nodes():
    for _ in range(4):
        sh("rm -f /sdcard/ui.xml; uiautomator dump /sdcard/ui.xml")
        text = sh("cat /sdcard/ui.xml")
        if "<hierarchy" in text:
            return [n for n in ET.fromstring(text[text.index("<?xml"):]).iter("node")]
        time.sleep(1)
    return []


def texts():
    return [t for n in nodes() for t in (n.get("text"), n.get("content-desc")) if t]


def seen(wanted, wait=15):
    end = time.time() + wait
    while True:
        found = texts()
        if any(wanted in t for t in found):
            return True
        if time.time() > end:
            return False
        time.sleep(0.5)


def tap(label, nth=0):
    for _ in range(5):
        found = [n for n in nodes() if label in (n.get("text"), n.get("content-desc"))]
        if len(found) > nth:
            x1, y1, x2, y2 = map(int, re.findall(r"\d+", found[nth].get("bounds")))
            sh(f"input tap {(x1 + x2) // 2} {(y1 + y2) // 2}")
            time.sleep(1)
            return
        time.sleep(1)
    raise RuntimeError(f"no {label!r} on screen: {texts()}")


def state():
    match = re.search(r"starts=(\d+) entries=(\d+) pid=(\d+)", " ".join(texts()))
    return tuple(map(int, match.groups())) if match else None


def pid():
    return sh(f"pidof {APP}").strip()


def front():
    return APP in sh("dumpsys activity activities | grep -m1 -E 'topResumedActivity|ResumedActivity'")


def crashes():
    log = adb("logcat", "-d", "-b", "main,crash,system")
    # The uiautomator tool itself sometimes crashes
    return [l for l in log.splitlines()
            if re.search(r"Fatal signal|FATAL EXCEPTION|panicked at", l) and "UiAutomation" not in l]


def clear_log():
    adb("logcat", "-c")


def save_log(name):
    (OUT / f"{name}.log").write_text(adb("logcat", "-d", "-b", "main,crash,system,events"))


def shot(name):
    data = subprocess.run(["adb", "exec-out", "screencap", "-p"], capture_output=True).stdout
    (OUT / f"{name}.png").write_bytes(data)


def start(wait=20):
    sh(f"am start -W -n {ACTIVITY}")
    return seen("starts=", wait)


def fresh():
    sh(f"am force-stop {APP}")
    clear_log()
    return start()


def check(name):
    assert any(name in names for names in GROUPS.values()), name

    def run(function):
        if only and name not in GROUPS[only]:
            return
        try:
            clear_log()
            ok, detail = function()
        except Exception as error:  # a broken screen is a result
            ok, detail = False, f"{type(error).__name__}: {error}"
        slug = re.sub(r"\W+", "-", name.lower())
        shot(slug)
        found = crashes()
        if found:
            detail += f"; {len(found)} crash lines, first: `{found[0].strip()[-160:]}`"
        if found or not ok:
            save_log(slug)
        rows.append((name, ok, detail))
        print("PASS" if ok else "FAIL", name, "-", detail, flush=True)
    return run


def config_change(command, undo):
    def run():
        fresh()
        tap("Open match")
        tap("+1")
        before = state()
        sh(command)
        time.sleep(4)
        visible = seen("Scoring", 10)
        after = state()
        if visible:
            tap("+1")
        last = state()
        shot("changed-" + re.sub(r"\W+", "-", command)[:40])
        sh(undo)
        time.sleep(3)
        ok = bool(visible and before and last and last[1] == before[1] + 1 and last[2] == before[2])
        return ok, f"before {before}, after {after}, after one more tap {last}"
    return run


def launches(count, reinstall):
    def run():
        bad = 0
        for index in range(count):
            if reinstall:
                adb("uninstall", APP)
                adb("install", apk)
            clear_log()
            sh(f"am force-stop {APP}")
            if not start(12) or crashes():
                bad += 1
                shot(f"bad-launch-{index}")
                save_log(f"bad-launch-{index}")
        return bad == 0, f"{bad} of {count} launches failed"
    return run


adb("install", "-r", apk, check=True)
sh("settings put system accelerometer_rotation 0; settings put system screen_off_timeout 1800000")

check("First launch")(lambda: (fresh(), f"state {state()}"))
check("Cold starts")(launches(25, False))
check("Fresh install starts")(launches(8, True))


@check("Back button")
def _():
    fresh()
    tap("Open match")
    tap("Alice")
    on_player = seen("Total")
    sh("input keyevent KEYCODE_BACK")
    first = seen("Scoring", 6)
    sh("input keyevent KEYCODE_BACK")
    second = seen("Open match", 6)
    return on_player and first and second, f"player {on_player}, back to match {first}, back to list {second}"


@check("Back gesture")
def _():
    sh("cmd overlay enable-exclusive --category com.android.internal.systemui.navbar.gestural")
    time.sleep(3)
    fresh()
    tap("Open match")
    tap("Alice")
    size = re.findall(r"\d+", sh("wm size"))
    y = int(size[1]) // 2
    sh(f"input swipe 0 {y} 500 {y} 150")
    first = seen("Scoring", 6)
    sh(f"input swipe 0 {y} 500 {y} 150")
    second = seen("Open match", 6)
    return first and second, f"back to match {first}, back to list {second}"


@check("Back leaves app without crash")
def _():
    fresh()
    sh("input keyevent KEYCODE_BACK")
    time.sleep(4)
    left, found = not front(), crashes()
    again = start()
    return left and not found and again, f"left {left}, crash lines {len(found)}, reopens {again}"


check("Rotation")(config_change("settings put system user_rotation 1", "settings put system user_rotation 0"))
check("Dark mode toggle")(config_change("cmd uimode night yes", "cmd uimode night no"))
check("Font size change")(config_change("settings put system font_scale 1.3", "settings put system font_scale 1.0"))
check("Display size change")(config_change("wm density 500", "wm density reset"))
check("Window resize")(config_change("wm size 1080x1600", "wm size reset"))
# What Android does when the wallpaper or the theme colours change
THEME = """settings put secure theme_customization_overlay_packages '{{"android.theme.customization.system_palette":"{0}","android.theme.customization.accent_color":"{0}","android.theme.customization.color_source":"preset"}}'"""
check("Theme colour change")(config_change(THEME.format("B3261E"), THEME.format("006D3B")))
check("Language change")(config_change(f"cmd locale set-app-locales {APP} --locales fr-FR",
                                        f"cmd locale set-app-locales {APP} --locales en-US"))


@check("Restore after force stop")
def _():
    fresh()
    tap("Open match")
    tap("+5")
    before = state()
    sh(f"am force-stop {APP}")
    start()
    after = state()
    return bool(before and after and after[1] == before[1] and after[0] == before[0] + 1), f"{before} then {after}"


@check("Restore after background kill")
def _():
    fresh()
    tap("Open match")
    tap("+5")
    before = state()
    sh("input keyevent KEYCODE_HOME")
    time.sleep(3)
    sh(f"am kill {APP}")
    time.sleep(2)
    killed = not pid()
    start()
    after = state()
    return bool(killed and before and after and after[1] == before[1]), f"killed {killed}, {before} then {after}"


@check("Background and return")
def _():
    fresh()
    tap("Open match")
    before = state()
    sh("input keyevent KEYCODE_HOME")
    time.sleep(20)
    start()
    tap("+1")
    after = state()
    return bool(before and after and after[2] == before[2] and after[1] == before[1] + 1), f"{before} then {after}"


@check("Screen off and on")
def _():
    fresh()
    tap("Open match")
    before = state()
    sh("input keyevent KEYCODE_SLEEP")
    time.sleep(20)
    sh("input keyevent KEYCODE_WAKEUP; wm dismiss-keyguard")
    time.sleep(3)
    tap("+1")
    after = state()
    return bool(before and after and after[1] == before[1] + 1), f"{before} then {after}"


@check("Screen stays awake")
def _():
    fresh()
    held = "KEEP_SCREEN_ON" in sh(f"dumpsys window windows | grep -A25 '{ACTIVITY}'")
    return held, f"KEEP_SCREEN_ON on the window: {held}"


@check("Text entry")
def _():
    fresh()
    tap("Open match")
    tap("Bruno")
    before = state()
    fields = [n for n in nodes() if n.get("class") == "android.widget.EditText"]
    x1, y1, x2, y2 = map(int, re.findall(r"\d+", fields[1].get("bounds")))
    sh(f"input tap {(x1 + x2) // 2} {(y1 + y2) // 2}")
    time.sleep(3)
    shot("keyboard-open")
    sh("input text -4.25")
    sh("input keyevent KEYCODE_ENTER")
    time.sleep(2)
    after = state()
    shown = seen("-4.25", 5)
    return bool(before and after and after[1] == before[1] + 1 and shown), f"{before} then {after}, -4.25 shown {shown}"


webview = re.search(r"Current WebView package.*", sh("dumpsys webviewupdate"))
lines = [
    f"## {variant} {only or 'all'}", "",
    f"Android {sh('getprop ro.build.version.release').strip()} (API {sh('getprop ro.build.version.sdk').strip()}), "
    f"{webview.group(0).strip() if webview else 'WebView version unknown'}, "
    f"APK {Path(apk).stat().st_size / 1e6:.1f} MB", "",
    "| Check | Result | Detail |", "| --- | --- | --- |",
]
for name, ok, detail in rows:
    clean = detail.replace("|", "/").replace("\n", " ")
    lines.append(f"| {name} | {'pass' if ok else '**FAIL**'} | {clean} |")
(OUT / "report.md").write_text("\n".join(lines) + "\n")
