// Injected into the WhatsApp page (main frame) by RZap.
//
// A click on a link to another site that WhatsApp itself does not handle is
// sent through window.open(url): RZap receives that as a new-window request
// and opens the address in the default browser. This covers target="_blank"
// links and same-tab links alike, so the WhatsApp page is never replaced.
(() => {
  const internal = /(^|\.)whatsapp\.com$/i;

  const externalHref = (a) => {
    try {
      const url = new URL(a.href, location.href);
      if (url.protocol !== "http:" && url.protocol !== "https:") return null;
      return internal.test(url.hostname) ? null : url.href;
    } catch {
      return null;
    }
  };

  const onClick = (event) => {
    // WhatsApp handled it (for example its "suspicious link" dialog).
    if (event.defaultPrevented) return;
    if (event.type === "click" && event.button !== 0) return;
    if (event.type === "auxclick" && event.button !== 1) return;
    const a = event.target instanceof Element ? event.target.closest("a[href]") : null;
    if (!a || a.hasAttribute("download")) return;
    const href = externalHref(a);
    if (!href) return;
    event.preventDefault();
    window.open(href, "_blank", "noopener,noreferrer");
  };

  // Bubble phase on window: runs after WhatsApp's own handlers.
  window.addEventListener("click", onClick);
  window.addEventListener("auxclick", onClick);
})();
