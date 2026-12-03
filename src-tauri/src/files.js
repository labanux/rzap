// Injected into the WhatsApp page (main frame) by RZap.
//
// WebKitGTK does not give the page the files of a paste or a drop: a pasted
// image arrives as an empty clipboardData, and dropped files arrive as a
// "text/uri-list" drag with no files (only <input type="file"> gets them).
// So WhatsApp never saw them. RZap reads the files natively and calls the
// helpers below, which replay the paste or the drag with a DataTransfer
// holding the files, the way a Chromium-based browser would deliver it.
(() => {
  const toFile = ({ name, type, data }) => {
    const bin = atob(data || "");
    const bytes = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
    return new File([bytes], name, { type, lastModified: Date.now() });
  };

  const transfer = (files, text) => {
    const dt = new DataTransfer();
    for (const f of files) dt.items.add(toFile(f));
    if (text) dt.setData("text/plain", text);
    dt.dropEffect = "copy";
    return dt;
  };

  const fire = (type, target, dataTransfer, x, y) =>
    target.dispatchEvent(
      new DragEvent(type, {
        dataTransfer,
        bubbles: true,
        cancelable: true,
        composed: true,
        clientX: x,
        clientY: y,
      }),
    );

  // A file drag from the desktop that RZap is relaying: {preview, target, x, y, done}.
  let drag = null;

  const onTrustedDrag = (e) => {
    if (!drag || !e.isTrusted) return;
    // WebKit fills file inputs itself.
    if (e.target instanceof HTMLInputElement && e.target.type === "file") return;
    e.preventDefault(); // accept the drop
    e.stopImmediatePropagation(); // WhatsApp gets the relayed events instead
    if (e.dataTransfer) e.dataTransfer.dropEffect = "copy";
    if (drag.done) {
      if (e.type === "drop") drag = null;
      return;
    }
    if (e.type === "dragleave" || e.type === "drop") return;
    drag.x = e.clientX;
    drag.y = e.clientY;
    const target = document.elementFromPoint(e.clientX, e.clientY) || document.body;
    if (target !== drag.target) {
      if (drag.target) fire("dragleave", drag.target, drag.preview, e.clientX, e.clientY);
      fire("dragenter", target, drag.preview, e.clientX, e.clientY);
      drag.target = target;
    }
    fire("dragover", target, drag.preview, e.clientX, e.clientY);
  };
  for (const type of ["dragenter", "dragover", "dragleave", "drop"]) {
    window.addEventListener(type, onTrustedDrag, true);
  }

  const api = {
    // Files are being dragged over the window: [{name, type}].
    dragStart(files) {
      if (drag && !drag.done) return;
      const preview = transfer(files.map(({ name, type }) => ({ name, type, data: "" })), "");
      drag = { preview, target: null, x: 0, y: 0, done: false };
    },

    // The drag left without a drop.
    dragCancel() {
      if (drag && !drag.done && drag.target) {
        fire("dragleave", drag.target, drag.preview, drag.x, drag.y);
      }
      drag = null;
    },

    // The files were dropped: [{name, type, data (base64)}].
    drop(files) {
      const d = drag || { x: 0, y: 0, target: null };
      const target = document.elementFromPoint(d.x, d.y) || d.target || document.body;
      fire("drop", target, transfer(files, ""), d.x, d.y);
      // Swallow WebKit's own (file-less) drop that is still on its way.
      drag = { ...d, done: true };
      setTimeout(() => {
        if (drag && drag.done) drag = null;
      }, 1000);
    },

    // Ctrl+V with files or an image on the clipboard; `text` is any plain
    // text that came with it (WhatsApp decides which to use, as in Chrome).
    paste(files, text) {
      const target = document.activeElement || document.body;
      const event = new ClipboardEvent("paste", {
        clipboardData: transfer(files, text),
        bubbles: true,
        cancelable: true,
        composed: true,
      });
      // A replayed paste has no default action, so insert the text ourselves
      // if the page did not handle it.
      if (target.dispatchEvent(event) && text) document.execCommand("insertText", false, text);
    },
  };

  Object.defineProperty(window, "__rzapFiles", { value: Object.freeze(api) });
})();
