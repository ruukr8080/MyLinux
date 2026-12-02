#!/usr/bin/env python3
"""Capture a target reference URL via chromium-agent (CDP) without manual clicking.

Usage:
  capture-url.py <url> <out.png> [--port 9222] [--wait 2.5] [--scroll-y 0]
"""

import argparse
import base64
import json
import subprocess
import sys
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


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("url")
    ap.add_argument("out_png")
    ap.add_argument("--port", type=int, default=9222)
    ap.add_argument("--wait", type=float, default=2.5)
    ap.add_argument("--scroll-y", type=int, default=0)
    args = ap.parse_args()

    ensure_chromium(args.port, args.url)

    encoded = urllib.parse.quote(args.url, safe=":/?&=%#-_.")
    tab = cdp_json(args.port, f"/json/new?{encoded}", method="PUT")
    tab_id = tab.get("id")
    ws_url = tab.get("webSocketDebuggerUrl")
    if not ws_url:
        print("error: no webSocketDebuggerUrl returned by CDP", file=sys.stderr)
        return 1

    time.sleep(args.wait)

    # Prefer websocket-client or websockets if installed; otherwise fall back to grim capture.
    captured = False
    try:
        import websocket  # type: ignore

        ws = websocket.create_connection(ws_url, timeout=10)
        if args.scroll_y > 0:
            ws.send(
                json.dumps(
                    {
                        "id": 1,
                        "method": "Runtime.evaluate",
                        "params": {"expression": f"window.scrollTo(0, {args.scroll_y})"},
                    }
                )
            )
            ws.recv()
            time.sleep(0.4)
        ws.send(json.dumps({"id": 2, "method": "Page.captureScreenshot", "params": {"format": "png"}}))
        while True:
            msg = json.loads(ws.recv())
            if msg.get("id") == 2:
                b64 = msg.get("result", {}).get("data")
                if b64:
                    with open(args.out_png, "wb") as f:
                        f.write(base64.b64decode(b64))
                    captured = True
                break
        ws.close()
    except Exception:
        # Fallback: focus via CDP activate and capture full Wayland screen with grim
        if tab_id:
            try:
                cdp_json(args.port, f"/json/activate/{tab_id}")
            except Exception:
                pass
        time.sleep(0.5)
        subprocess.run(["grim", args.out_png], check=True)
        captured = True

    if tab_id:
        try:
            cdp_json(args.port, f"/json/close/{tab_id}")
        except Exception:
            pass

    if captured:
        print(f"CAPTURED: {args.out_png}")
        return 0
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
