#!/usr/bin/env python3
"""Animation & Motion inspection helper for design-clone-inspector.

Subcommands:
  inspect-web <url> [--port 9222] [--wait 2.0]
      Extracts CSS transitions & Web Animations API specs via chromium-agent CDP.

  filmstrip --cmd "<trigger>" --out <out.png> [--cleanup "<cmd>"]
            [--frames 6] [--interval 0.04] [--crop x,y,w,h]
      Captures rapid grim keyframes during a Wayland UI transition and stitches
      a labeled contact sheet PNG + prints per-frame pixel-delta JSON.
"""

import argparse
import json
import os
import subprocess
import sys
import tempfile
import time
import urllib.parse
import urllib.request


def cdp_json(port: int, path: str, method: str = "GET"):
    req = urllib.request.Request(f"http://127.0.0.1:{port}{path}", method=method)
    with urllib.request.urlopen(req, timeout=5) as resp:
        return json.loads(resp.read().decode("utf-8"))


def ensure_chromium(port: int, url: str):
    try:
        cdp_json(port, "/json/version")
        return
    except Exception:
        pass
    res = subprocess.run(
        ["chromium-agent", "start", url],
        capture_output=True,
        text=True,
        timeout=30,
    )
    if res.returncode != 0:
        raise RuntimeError(f"chromium-agent start failed: {res.stderr.strip()}")


MOTION_JS = r"""
(() => {
  const anims = (document.getAnimations ? document.getAnimations() : []).slice(0, 30).map(a => {
    const t = a.effect && a.effect.getTiming ? a.effect.getTiming() : {};
    return {
      id: a.id || null,
      playState: a.playState,
      duration: t.duration,
      easing: t.easing,
      delay: t.delay,
      iterations: t.iterations,
    };
  });
  const transitions = new Map();
  const els = document.querySelectorAll('button, a, input, [role="option"], [role="button"], [role="dialog"]');
  for (const el of Array.from(els).slice(0, 120)) {
    const cs = getComputedStyle(el);
    if (cs.transitionDuration && cs.transitionDuration !== '0s') {
      const key = `${cs.transitionProperty} | ${cs.transitionDuration} | ${cs.transitionTimingFunction}`;
      transitions.set(key, (transitions.get(key) || 0) + 1);
    }
  }
  const topTransitions = Array.from(transitions.entries())
    .sort((a, b) => b[1] - a[1])
    .slice(0, 15)
    .map(([spec, count]) => ({ spec, count }));
  return JSON.stringify({ animations: anims, topTransitions });
})()
"""


def cmd_inspect_web(args) -> int:
    ensure_chromium(args.port, args.url)
    encoded = urllib.parse.quote(args.url, safe=":/?&=%#-_.")
    tab = cdp_json(args.port, f"/json/new?{encoded}", method="PUT")
    tab_id = tab.get("id")
    ws_url = tab.get("webSocketDebuggerUrl")
    time.sleep(args.wait)

    try:
        import websocket  # type: ignore

        ws = websocket.create_connection(ws_url, timeout=10)
        ws.send(
            json.dumps(
                {
                    "id": 1,
                    "method": "Runtime.evaluate",
                    "params": {"expression": MOTION_JS, "returnByValue": True},
                }
            )
        )
        while True:
            msg = json.loads(ws.recv())
            if msg.get("id") == 1:
                val = msg.get("result", {}).get("result", {}).get("value", "{}")
                print(val)
                break
        ws.close()
        return 0
    except ImportError:
        print(json.dumps({"error": "python websocket-client not installed; skipping CDP JS eval"}))
        return 1
    finally:
        if tab_id:
            try:
                cdp_json(args.port, f"/json/close/{tab_id}")
            except Exception:
                pass


def cmd_filmstrip(args) -> int:
    from PIL import Image, ImageChops, ImageDraw  # type: ignore

    crop_box = None
    grim_geom = None
    if args.crop:
        x, y, w, h = [int(v.strip()) for v in args.crop.split(",")]
        grim_geom = f"{x},{y} {w}x{h}"

    os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
    tmpdir = tempfile.mkdtemp(prefix="neuzot-motion-")
    paths = []
    timestamps = []

    try:
        t0 = time.monotonic()
        proc = subprocess.Popen(args.cmd, shell=True)
        for i in range(args.frames):
            target_t = t0 + i * args.interval
            now = time.monotonic()
            if target_t > now:
                time.sleep(target_t - now)
            out_f = os.path.join(tmpdir, f"f_{i:02d}.png")
            ts_ms = int((time.monotonic() - t0) * 1000)
            grim_cmd = ["grim", "-l", "0"]
            if grim_geom:
                grim_cmd += ["-g", grim_geom]
            grim_cmd.append(out_f)
            subprocess.run(grim_cmd, check=True)
            paths.append(out_f)
            timestamps.append(ts_ms)
        try:
            proc.wait(timeout=3)
        except subprocess.TimeoutExpired:
            pass

        imgs = []
        for p in paths:
            im = Image.open(p).convert("RGB")
            if crop_box:
                im = im.crop(crop_box)
            imgs.append(im)

        # Compute mean absolute pixel diff between consecutive frames
        deltas = [0.0]
        for i in range(1, len(imgs)):
            diff = ImageChops.difference(imgs[i], imgs[i - 1])
            hist = diff.histogram()
            # 3 channels * 256 bins
            total_px = imgs[i].width * imgs[i].height * 3
            weighted = sum((idx % 256) * cnt for idx, cnt in enumerate(hist))
            deltas.append(round(weighted / max(total_px, 1), 3))

        # Build 2-row or 1-row contact sheet scaled to thumb width 480px
        thumb_w = 480
        scale = thumb_w / max(imgs[0].width, 1)
        thumb_h = max(1, int(imgs[0].height * scale))
        cols = min(3, len(imgs))
        rows = (len(imgs) + cols - 1) // cols
        pad = 12
        header_h = 26

        sheet = Image.new(
            "RGB",
            (cols * (thumb_w + pad) + pad, rows * (thumb_h + header_h + pad) + pad),
            (18, 19, 22),
        )
        draw = ImageDraw.Draw(sheet)
        for idx, im in enumerate(imgs):
            r = idx // cols
            c = idx % cols
            x = pad + c * (thumb_w + pad)
            y = pad + r * (thumb_h + header_h + pad)
            label = f"F{idx}  t={timestamps[idx]}ms  dRGB={deltas[idx]:.2f}"
            draw.text((x + 4, y + 4), label, fill=(220, 224, 232))
            thumb = im.resize((thumb_w, thumb_h), Image.Resampling.LANCZOS)
            sheet.paste(thumb, (x, y + header_h))

        sheet.save(args.out)
        summary = {
            "out": args.out,
            "frames": len(imgs),
            "timestamps_ms": timestamps,
            "deltas_rgb": deltas,
            "motion_detected": any(d > 0.15 for d in deltas[1:]),
        }
        print(json.dumps(summary))
        return 0
    finally:
        if args.cleanup:
            subprocess.run(args.cleanup, shell=True, check=False)
        for p in paths:
            try:
                os.remove(p)
            except OSError:
                pass
        try:
            os.rmdir(tmpdir)
        except OSError:
            pass


def main() -> int:
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="subcmd", required=True)

    p_web = sub.add_parser("inspect-web")
    p_web.add_argument("url")
    p_web.add_argument("--port", type=int, default=9222)
    p_web.add_argument("--wait", type=float, default=2.0)
    p_web.set_defaults(func=cmd_inspect_web)

    p_fs = sub.add_parser("filmstrip")
    p_fs.add_argument("--cmd", required=True)
    p_fs.add_argument("--out", required=True)
    p_fs.add_argument("--cleanup", default=None)
    p_fs.add_argument("--frames", type=int, default=6)
    p_fs.add_argument("--interval", type=float, default=0.04)
    p_fs.add_argument("--crop", default=None, help="x,y,w,h")
    p_fs.set_defaults(func=cmd_filmstrip)

    args = ap.parse_args()
    return args.func(args)


if __name__ == "__main__":
    raise SystemExit(main())
