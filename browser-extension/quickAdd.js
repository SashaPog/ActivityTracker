// @ts-check
// The popup's "Hide this site" (SPEC §6.6): a rule for the tab's host, sent
// through the background to the local app.

import { TELLING, siteName } from "./popupModel.js";

/**
 * @param {unknown} msg a reply of the app
 * @returns {string[]}
 */
function names(msg) {
  const all =
    typeof msg === "object" && msg !== null && "names" in msg ? msg.names : [];
  return Array.isArray(all) ? all.filter((n) => typeof n === "string") : [];
}

/**
 * What to say about a `quick_add_result`.
 * @param {unknown} msg
 */
function outcome(msg) {
  const m = /** @type {{ok?: unknown, error?: unknown}} */ (msg);
  return m.ok === true
    ? "Hidden from now on. Undo it on the app's Privacy screen."
    : `Not added: ${String(m.error)}`;
}

/** The level picked in the form, and the alias typed. */
function picked(/** @type {HTMLFormElement} */ form) {
  const level =
    new FormData(form).get("level") === "alias" ? "alias" : "ignore";
  const field = /** @type {HTMLInputElement} */ (form.querySelector("#alias"));
  const past = /** @type {HTMLInputElement} */ (form.querySelector("#past"));
  return { level, field, alias: field.value.trim(), past: past.checked };
}

/** Shows the alias field and its warning as the choices ask. */
function update(
  /** @type {HTMLFormElement} */ form,
  /** @type {HTMLElement} */ hint,
) {
  const { level, field, alias } = picked(form);
  field.hidden = level !== "alias";
  field.required = level === "alias";
  hint.hidden = level !== "alias" || !TELLING.test(alias);
}

/**
 * @param {(id: string) => HTMLElement} el
 */
export function createQuickAdd(el) {
  const button = /** @type {HTMLButtonElement} */ (el("hide"));
  const form = /** @type {HTMLFormElement} */ (el("quick"));
  /** @type {string | null} */
  let host = null;
  /** @type {string | null} */
  let site = null;
  let asked = 0;

  const show = (/** @type {boolean} */ open) => {
    form.hidden = !open;
    button.hidden = open;
  };
  button.addEventListener("click", () => {
    const name = siteName(host ?? "", site);
    el("quick-host").textContent = `Hide ${name} and its subdomains`;
    el("quick-result").textContent = "";
    show(true);
    update(form, el("alias-hint"));
    void chrome.runtime.sendMessage({ t: "get_aliases" });
  });
  el("quick-cancel").addEventListener("click", () => {
    show(false);
  });
  form.addEventListener("input", () => {
    update(form, el("alias-hint"));
  });
  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const { level, alias, past } = picked(form);
    asked += 1;
    void chrome.runtime.sendMessage({
      t: "quick_add",
      req_id: asked,
      host,
      level,
      alias_name: level === "alias" ? alias : undefined,
      apply_past: past,
    });
    show(false);
  });
  chrome.runtime.onMessage.addListener((/** @type {unknown} */ msg) => {
    const t =
      typeof msg === "object" && msg !== null && "t" in msg ? msg.t : null;
    if (t === "aliases") {
      el("aliases").replaceChildren(...names(msg).map((n) => new Option(n)));
    }
    if (t === "quick_add_result") el("quick-result").textContent = outcome(msg);
    return false;
  });

  return {
    /** The site the app named for the tab, if it did. */
    setSite(/** @type {string | null} */ next) {
      site = next;
    },
    /** The host of the popup's tab; none: nothing to hide. */
    setHost(/** @type {string | null} */ next) {
      // An open form keeps the host it was opened for.
      if (!form.hidden) return;
      host = next;
      button.disabled = next === null;
    },
  };
}
