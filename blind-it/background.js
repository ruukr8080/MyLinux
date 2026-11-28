const ext = globalThis.browser ?? globalThis.chrome;
const menusApi = ext.menus ?? ext.contextMenus;

const ROOT_ID = "blind-it-root";
const ACTIONS = {
  REMOVE: "blind-it-remove",
  HIDE: "blind-it-hide",
  REMEMBER: "blind-it-remember",
  CLEAR: "blind-it-clear"
};

function createMenus() {
  menusApi.removeAll(() => {
    menusApi.create({
      id: ROOT_ID,
      title: "blind it.",
      contexts: ["all"]
    });

    menusApi.create({
      id: ACTIONS.REMOVE,
      parentId: ROOT_ID,
      title: "임시 제거 (현재 페이지)",
      contexts: ["all"]
    });

    menusApi.create({
      id: ACTIONS.HIDE,
      parentId: ROOT_ID,
      title: "임시 가리기 (자리 유지)",
      contexts: ["all"]
    });

    menusApi.create({
      id: ACTIONS.REMEMBER,
      parentId: ROOT_ID,
      title: "이 사이트에서 기억하기",
      contexts: ["all"]
    });

    menusApi.create({
      id: "blind-it-sep",
      parentId: ROOT_ID,
      type: "separator",
      contexts: ["all"]
    });

    menusApi.create({
      id: ACTIONS.CLEAR,
      parentId: ROOT_ID,
      title: "이 사이트 기억 초기화",
      contexts: ["all"]
    });
  });
}

if (ext.runtime && ext.runtime.onInstalled) {
  ext.runtime.onInstalled.addListener(createMenus);
}
createMenus();

menusApi.onClicked.addListener((info, tab) => {
  if (!tab || tab.id == null) return;

  let mode = null;
  if (info.menuItemId === ACTIONS.REMOVE) mode = "remove";
  else if (info.menuItemId === ACTIONS.HIDE) mode = "hide";
  else if (info.menuItemId === ACTIONS.REMEMBER) mode = "remember";
  else if (info.menuItemId === ACTIONS.CLEAR) mode = "clear";
  else return;

  const frameId = typeof info.frameId === "number" ? info.frameId : 0;
  const targetFrameId = mode === "clear" ? 0 : frameId;

  const payload = {
    type: "BLIND_IT",
    mode,
    targetElementId: info.targetElementId ?? null,
    frameId: targetFrameId
  };

  try {
    const maybePromise = ext.tabs.sendMessage(tab.id, payload, { frameId: targetFrameId });
    if (maybePromise && typeof maybePromise.catch === "function") {
      maybePromise.catch((err) => {
        console.warn("[blind-it] sendMessage failed:", err);
      });
    }
  } catch (err) {
    console.warn("[blind-it] sendMessage error:", err);
  }
});
