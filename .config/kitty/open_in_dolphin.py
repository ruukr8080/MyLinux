import os
import subprocess
from urllib.parse import unquote, urlparse

from kittens.tui.handler import result_handler
from kitty.fast_data_types import click_mouse_url


def main(args: list[str]) -> str:
    return ""


def _resolve_local_path(url: str, cwd: str) -> str | None:
    purl = urlparse(url)
    if purl.scheme == "file":
        path = unquote(purl.path)
    elif not purl.scheme:
        path = unquote(url.split("#", 1)[0])
        if path.startswith("~"):
            path = os.path.expanduser(path)
        elif not os.path.isabs(path) and cwd:
            path = os.path.join(cwd, path)
    else:
        return None
    return os.path.normpath(path) if path else None


def _open_in_dolphin(path: str) -> None:
    if os.path.isdir(path):
        cmd = ["dolphin", path]
    elif os.path.exists(path):
        cmd = ["dolphin", "--select", path]
    else:
        parent = os.path.dirname(path)
        while parent and parent != "/" and not os.path.isdir(parent):
            parent = os.path.dirname(parent)
        cmd = ["dolphin", parent or os.path.expanduser("~")]

    subprocess.Popen(
        cmd,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        start_new_session=True,
    )


@result_handler(no_ui=True)
def handle_result(args: list[str], answer: str, target_window_id: int, boss) -> None:
    window = boss.window_id_map.get(target_window_id)
    if window is None:
        return

    prev_handler = window.open_url_handler

    def _dolphin_url_handler(b, w, url: str, hyperlink_id: int, cwd: str) -> bool:
        fallback_cwd = cwd or w.child.foreground_cwd or w.child.current_cwd or ""
        path = _resolve_local_path(url, fallback_cwd)
        if path:
            _open_in_dolphin(path)
            return True
        return False

    window.open_url_handler = _dolphin_url_handler
    try:
        click_mouse_url(window.os_window_id, window.tab_id, window.id)
    finally:
        window.open_url_handler = prev_handler
