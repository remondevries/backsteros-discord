(function () {
  if (window.__discordMinimalBootstrapped) return;
  window.__discordMinimalBootstrapped = true;

  const CSS = window.__DISCORD_MINIMAL_CSS || "";
  const TOOLBAR_CSS = window.__DISCORD_MINIMAL_TOOLBAR_CSS || "";
  const CHROME_CSS = window.__DISCORD_MINIMAL_CHROME_CSS || "";
  let minimalMode = localStorage.getItem("discord-minimal-mode") !== "full";
  let styleEl = null;
  let toolbarStyleEl = null;
  let chromeStyleEl = null;

  const isMac = /mac/i.test(navigator.platform);

  function applyPlatformClasses() {
    document.documentElement.classList.add("discord-minimal-app");
    if (isMac) document.documentElement.classList.add("discord-minimal-mac");
  }

  applyPlatformClasses();

  function injectToolbarStyles() {
    if (toolbarStyleEl && !document.getElementById("discord-minimal-toolbar-styles")) {
      toolbarStyleEl = null;
    }
    if (toolbarStyleEl || !TOOLBAR_CSS) return;
    toolbarStyleEl = document.createElement("style");
    toolbarStyleEl.id = "discord-minimal-toolbar-styles";
    toolbarStyleEl.textContent = TOOLBAR_CSS;
    (document.head || document.documentElement).appendChild(toolbarStyleEl);
  }

  function injectChromeStyles() {
    if (chromeStyleEl && !document.getElementById("discord-minimal-chrome-styles")) {
      chromeStyleEl = null;
    }
    if (chromeStyleEl || !CHROME_CSS) return;
    chromeStyleEl = document.createElement("style");
    chromeStyleEl.id = "discord-minimal-chrome-styles";
    chromeStyleEl.textContent = CHROME_CSS;
    (document.head || document.documentElement).appendChild(chromeStyleEl);
  }

  function injectMinimalStyles() {
    if (styleEl && !document.getElementById("discord-minimal-styles")) {
      styleEl = null;
    }
    if (!styleEl && CSS) {
      styleEl = document.createElement("style");
      styleEl.id = "discord-minimal-styles";
      styleEl.textContent = CSS;
      (document.head || document.documentElement).appendChild(styleEl);
    }
  }

  function applyModeClasses() {
    const html = document.documentElement;
    applyPlatformClasses();
    if (minimalMode) {
      html.classList.add("discord-minimal-clean");
      html.classList.remove("discord-minimal-full");
    } else {
      html.classList.add("discord-minimal-full");
      html.classList.remove("discord-minimal-clean");
    }
  }

  function modeClassesMissing() {
    const html = document.documentElement;
    if (!html.classList.contains("discord-minimal-app")) return true;
    if (minimalMode) return !html.classList.contains("discord-minimal-clean");
    return !html.classList.contains("discord-minimal-full");
  }

  /** Hide top Nitro promo bars that survive CSS (Discord changes classes often). */
  function hideNitroPromoBars() {
    if (!minimalMode) return;

    const nitroPromoPattern = /included with nitro|try nitro|game pass.*nitro|terms apply/i;

    for (const el of document.querySelectorAll('div[class*="notice"], div[class*="marketing"]')) {
      const text = el.textContent?.replace(/\s+/g, " ").trim() || "";
      const hasJumpIn = [...el.querySelectorAll("button, div[role='button'], a")].some(
        (btn) => btn.textContent?.trim() === "Jump In"
      );
      if (!hasJumpIn && !nitroPromoPattern.test(text)) continue;

      const bar = el.closest('div[class*="notice"]') || el;
      if (bar.dataset.discordMinimalHidden === "nitro-bar") continue;
      bar.dataset.discordMinimalHidden = "nitro-bar";
      bar.style.setProperty("display", "none", "important");
    }
  }

  function createToolbar() {
    if (document.getElementById("discord-minimal-toolbar")) return;

    const bar = document.createElement("div");
    bar.id = "discord-minimal-toolbar";
    bar.innerHTML = `
      <label class="dm-toggle-wrap" title="Toggle Clean UI">
        <span class="dm-switch">
          <input type="checkbox" id="dm-minimal-toggle" ${minimalMode ? "checked" : ""} aria-label="Clean UI" />
          <span class="dm-slider"></span>
        </span>
      </label>
    `;

    (document.body || document.documentElement).appendChild(bar);

    bar.querySelector("#dm-minimal-toggle").addEventListener("change", (event) => {
      setMode(event.target.checked ? "minimal" : "full");
    });

  }

  function syncToolbarToggle() {
    const toggle = document.querySelector("#dm-minimal-toggle");
    if (toggle) toggle.checked = minimalMode;
  }

  /** Close panels in the background — CSS hides them instantly first. */
  function closeOpenPanelsAsync() {
    requestAnimationFrame(() => {
      for (const label of ["Close User Profile", "Hide Member List"]) {
        document.querySelector(`[aria-label="${label}"]`)?.click();
      }
    });
  }

  function ensureInjected() {
    injectChromeStyles();
    injectMinimalStyles();
    injectToolbarStyles();
    createToolbar();
  }

  function applyMinimalState({ instant = false } = {}) {
    ensureInjected();
    applyModeClasses();
    syncToolbarToggle();

    if (minimalMode) {
      hideNitroPromoBars();
      if (!instant) closeOpenPanelsAsync();
    }
  }

  function setMode(mode) {
    minimalMode = mode === "minimal";

    // Instant visual update — CSS class flip, no DOM scan
    applyModeClasses();
    syncToolbarToggle();
    if (minimalMode) hideNitroPromoBars();

    // Persist + panel cleanup without blocking the UI
    requestAnimationFrame(() => {
      localStorage.setItem("discord-minimal-mode", mode);
      if (minimalMode) {
        hideNitroPromoBars();
        closeOpenPanelsAsync();
      }
    });
  }

  function toggleMemberList() {
    document
      .querySelector('[aria-label="Show Member List"], [aria-label="Hide Member List"]')
      ?.click();
  }

  function focusQuickSwitcher() {
    const isMac = navigator.platform.toLowerCase().includes("mac");
    document.dispatchEvent(
      new KeyboardEvent("keydown", {
        key: "k",
        code: "KeyK",
        ctrlKey: !isMac,
        metaKey: isMac,
        bubbles: true,
      })
    );
  }

  window.__discordMinimal = {
    setMode,
    isMinimal() {
      return minimalMode;
    },
    toggleMode() {
      setMode(minimalMode ? "full" : "minimal");
    },
    toggleMemberList,
    focusQuickSwitcher,
    reloadStyles: () => applyMinimalState(),
  };

  function start() {
    applyMinimalState({ instant: true });

    if (!document.body) return;

    // Restore injected assets and mode classes when Discord removes them
    let pending = false;
    const observer = new MutationObserver(() => {
      if (pending) return;
      pending = true;
      requestAnimationFrame(() => {
        pending = false;
        const styleMissing = !document.getElementById("discord-minimal-styles");
        const chromeMissing = !document.getElementById("discord-minimal-chrome-styles");
        const toolbarMissing = !document.getElementById("discord-minimal-toolbar");
        if (styleMissing || chromeMissing || toolbarMissing) {
          ensureInjected();
          applyModeClasses();
          syncToolbarToggle();
        } else if (modeClassesMissing()) {
          applyModeClasses();
        }
        if (minimalMode) hideNitroPromoBars();
      });
    });
    observer.observe(document.body, { childList: true, subtree: true });

    const htmlObserver = new MutationObserver(() => {
      if (
        modeClassesMissing() ||
        !document.documentElement.classList.contains("discord-minimal-app") ||
        (isMac && !document.documentElement.classList.contains("discord-minimal-mac"))
      ) {
        applyModeClasses();
      }
      if (minimalMode) hideNitroPromoBars();
    });
    htmlObserver.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ["class"],
    });
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", start);
  } else {
    start();
  }
})();
