"use strict";

// The server renders a watch link so the preview works without JavaScript.
document.querySelectorAll("[data-video]").forEach((preview) => {
  const { video, title, play } = preview.dataset;
  const button = document.createElement("button");
  button.type = "button";
  button.className = preview.className;
  button.setAttribute("aria-label", play + " " + title);
  button.append(...preview.childNodes);
  button.addEventListener("click", () => {
    const player = document.createElement("iframe");
    player.title = title;
    player.referrerPolicy = "strict-origin-when-cross-origin";
    player.allow = "autoplay; encrypted-media; picture-in-picture; fullscreen";
    player.allowFullscreen = true;
    player.src = "https://www.youtube-nocookie.com/embed/" + video + "?autoplay=1";
    button.replaceWith(player);
    player.focus();
  });
  preview.replaceWith(button);
});

function archiveEvents() {
  const upcoming = document.querySelector("[data-upcoming]");
  if (!upcoming) return;
  const archive = document.querySelector("[data-archived]");
  const now = Date.now();
  let nextEnd = Infinity;
  upcoming.querySelectorAll("[data-event]").forEach((event) => {
    const end = Date.parse(event.dataset.end);
    if (!Number.isFinite(end)) return;
    if (end <= now) {
      event.querySelector(".calendar-link")?.remove();
      archive.append(event);
    } else {
      nextEnd = Math.min(nextEnd, end);
    }
  });
  document.querySelector("[data-archive]").hidden = !archive.childElementCount;
  document.querySelector("[data-no-events]").hidden = !!upcoming.childElementCount;
  if (Number.isFinite(nextEnd)) {
    // Avoid overflowing the browser timer for events many weeks away.
    setTimeout(archiveEvents, Math.min(nextEnd - now, 86400000));
  }
}

archiveEvents();

function setupNav() {
  const header = document.querySelector(".site-header");
  const toggle = header?.querySelector(".nav-toggle");
  if (!header || !toggle) return;
  document.documentElement.classList.add("nav-ready");
  const setOpen = (open) => {
    header.toggleAttribute("data-nav-open", open);
    toggle.setAttribute("aria-expanded", String(open));
  };
  toggle.addEventListener("click", () => {
    setOpen(toggle.getAttribute("aria-expanded") !== "true");
  });
  document.addEventListener("keydown", (event) => {
    if (event.key !== "Escape" || toggle.getAttribute("aria-expanded") !== "true") {
      return;
    }
    setOpen(false);
    toggle.focus();
  });
}

setupNav();
