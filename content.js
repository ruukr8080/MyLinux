(() => {
  const ext = globalThis.browser ?? globalThis.chrome;
  const MSG_TYPE = "BLIND_IT";
  const FRAME_MSG_SOURCE = "blind-it-frame";
  const STORAGE_KEY = "blindItSiteRules";

  const PROTECTED_TAGS = new Set([
    "HTML", "BODY", "MAIN", "HEADER", "NAV", "FOOTER", "ARTICLE", "SECTION"
  ]);
  const AD_HINT_RE = /(^|[-_])(ad|ads|advert|banner|promo|sponsor)([-_]|$)/i;

  let lastRightClickedEl = null;
  document.addEventListener(
    "contextmenu",
    (event) => {
      if (event.target instanceof Element) {
        lastRightClickedEl = event.target;
      }
    },
    true
  );

  function storageGet(key) {
    return new Promise((resolve) => {
      try {
        const res = ext.storage.local.get(key, (items) => {
          resolve((items && items[key]) || {});
        });
        if (res && typeof res.then === "function") {
          res.then((items) => resolve((items && items[key]) || {})).catch(() => resolve({}));
        }
      } catch {
        resolve({});
      }
    });
  }

  function storageSet(obj) {
    return new Promise((resolve) => {
      try {
        const res = ext.storage.local.set(obj, () => resolve());
        if (res && typeof res.then === "function") {
          res.then(() => resolve()).catch(() => resolve());
        }
      } catch {
        resolve();
      }
    });
  }

  function pickTargetToBlind(el) {
    if (!el || !(el instanceof Element)) return null;
    if (PROTECTED_TAGS.has(el.tagName)) return null;

    if (el.tagName === "IFRAME") {
      return el;
    }

    const anchor = el.closest("a");
    if (anchor && !PROTECTED_TAGS.has(anchor.tagName)) {
      const parent = anchor.parentElement;
      if (
        parent &&
        !PROTECTED_TAGS.has(parent.tagName) &&
        parent.children.length === 1 &&
        (
          parent.tagName === "INS" ||
          parent.tagName === "ASIDE" ||
          parent.tagName === "FIGURE" ||
          AD_HINT_RE.test(parent.id) ||
          AD_HINT_RE.test(typeof parent.className === "string" ? parent.className : "")
        )
      ) {
        return parent;
      }
      return anchor;
    }

    return el;
  }

  function buildSelector(el) {
    if (!el || !(el instanceof Element)) return null;

    if (el.id && !/^\d/.test(el.id)) {
      const byId = `#${CSS.escape(el.id)}`;
      if (document.querySelectorAll(byId).length === 1) {
        return byId;
      }
    }

    if (el.tagName === "IFRAME") {
      const src = el.getAttribute("src");
      if (src && !src.startsWith("about:") && !src.startsWith("javascript:")) {
        try {
          const parsed = new URL(src, location.href);
          const prefix = `${parsed.origin}${parsed.pathname}`;
          const bySrc = `iframe[src^="${CSS.escape(prefix)}"]`;
          if (document.querySelectorAll(bySrc).length >= 1) {
            return bySrc;
          }
        } catch {
          // URL 파싱 실패 시 DOM 경로 셀렉터로 폴백
        }
      }
    }

    const parts = [];
    let cur = el;
    while (cur && cur.nodeType === Node.ELEMENT_NODE && cur.tagName !== "HTML") {
      const tag = cur.tagName.toLowerCase();
      if (cur.id && !/^\d/.test(cur.id)) {
        parts.unshift(`#${CSS.escape(cur.id)}`);
        break;
      }

      const parent = cur.parentElement;
      if (!parent) {
        parts.unshift(tag);
        break;
      }

      const siblings = Array.from(parent.children).filter(
        (child) => child.tagName === cur.tagName
      );
      if (siblings.length > 1) {
        const index = siblings.indexOf(cur) + 1;
        parts.unshift(`${tag}:nth-of-type(${index})`);
      } else {
        parts.unshift(tag);
      }
      cur = parent;
    }

    return parts.join(" > ");
  }

  function applyBlind(el, mode) {
    if (!el) return;
    if (mode === "hide") {
      el.style.setProperty("visibility", "hidden", "important");
      el.style.setProperty("pointer-events", "none", "important");
      el.dataset.blindItHidden = "1";
    } else {
      el.remove();
    }
  }

  async function saveRuleForHost(selector) {
    if (!selector) return;
    const host = location.hostname || location.origin;
    const rules = await storageGet(STORAGE_KEY);
    const list = Array.isArray(rules[host]) ? rules[host] : [];
    if (!list.includes(selector)) {
      list.push(selector);
      rules[host] = list;
      await storageSet({ [STORAGE_KEY]: rules });
    }
  }

  async function clearRulesForHost() {
    const host = location.hostname || location.origin;
    const rules = await storageGet(STORAGE_KEY);
    if (host in rules) {
      delete rules[host];
      await storageSet({ [STORAGE_KEY]: rules });
    }
  }

  let cachedSelectors = [];
  function applySavedSelectors() {
    if (cachedSelectors.length === 0) return;
    for (const selector of cachedSelectors) {
      try {
        const matches = document.querySelectorAll(selector);
        for (const match of matches) {
          if (!PROTECTED_TAGS.has(match.tagName)) {
            match.remove();
          }
        }
      } catch {
        // 잘못된 셀렉터는 무시
      }
    }
  }

  async function initSiteRules() {
    if (window !== window.top) return;
    const host = location.hostname || location.origin;
    const rules = await storageGet(STORAGE_KEY);
    cachedSelectors = Array.isArray(rules[host]) ? rules[host] : [];
    if (cachedSelectors.length === 0) return;

    applySavedSelectors();

    let scheduled = false;
    const observer = new MutationObserver(() => {
      if (scheduled || cachedSelectors.length === 0) return;
      scheduled = true;
      requestAnimationFrame(() => {
        scheduled = false;
        applySavedSelectors();
      });
    });

    if (document.body) {
      observer.observe(document.body, { childList: true, subtree: true });
    }
  }

  async function handleActionOnTarget(victim, mode) {
    if (!victim) return;
    if (mode === "remember") {
      const selector = buildSelector(victim);
      if (selector && !cachedSelectors.includes(selector)) {
        cachedSelectors.push(selector);
      }
      await saveRuleForHost(selector);
      applyBlind(victim, "remove");
    } else {
      applyBlind(victim, mode);
    }
  }

  ext.runtime.onMessage.addListener((msg) => {
    if (!msg || msg.type !== MSG_TYPE) return;

    if (msg.mode === "clear") {
      cachedSelectors = [];
      clearRulesForHost();
      return;
    }

    // 서브프레임(<iframe>) 내부에서 우클릭한 경우 부모 프레임으로 위임
    if (window !== window.top) {
      window.parent.postMessage(
        { source: FRAME_MSG_SOURCE, mode: msg.mode },
        "*"
      );
      return;
    }

    const target =
      ext.menus && typeof ext.menus.getTargetElement === "function" && msg.targetElementId != null
        ? ext.menus.getTargetElement(msg.targetElementId)
        : lastRightClickedEl;

    const victim = pickTargetToBlind(target);
    handleActionOnTarget(victim, msg.mode);
  });

  window.addEventListener("message", (event) => {
    if (!event.data || event.data.source !== FRAME_MSG_SOURCE) return;

    const iframes = document.querySelectorAll("iframe");
    for (const iframe of iframes) {
      if (iframe.contentWindow === event.source) {
        if (window !== window.top) {
          window.parent.postMessage(
            { source: FRAME_MSG_SOURCE, mode: event.data.mode },
            "*"
          );
        } else {
          handleActionOnTarget(iframe, event.data.mode);
        }
        return;
      }
    }
  });

  initSiteRules();
})();
