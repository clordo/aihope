"use strict";

const archive = document.querySelector("[data-archived]");
if (archive) {
  document.querySelectorAll("[data-event]").forEach((event) => {
    const end = Date.parse(event.dataset.end);
    if (Number.isFinite(end) && end < Date.now()) archive.append(event);
  });
  const archiveSection = document.querySelector("[data-archive]");
  if (archiveSection)
    archiveSection.hidden = !archive.querySelector("[data-event]");
}
