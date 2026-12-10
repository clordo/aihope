"use strict";

document.querySelectorAll("[data-video]").forEach((stage) => {
  const link = stage.querySelector("[data-play]");
  if (!link || !/^[\w-]{11}$/.test(stage.dataset.video)) return;
  const image = stage.querySelector("img");
  if (image) {
    const unavailable = () => {
      image.hidden = true;
    };
    image.addEventListener("error", unavailable, { once: true });
    if (image.complete && image.naturalWidth === 0) unavailable();
  }
  link.addEventListener("click", (event) => {
    if (
      event.button !== 0 ||
      event.metaKey ||
      event.ctrlKey ||
      event.shiftKey ||
      event.altKey
    )
      return;
    event.preventDefault();
    const player = document.createElement("iframe");
    player.src = `https://www.youtube-nocookie.com/embed/${stage.dataset.video}?autoplay=1&rel=0`;
    player.title = stage.dataset.title;
    player.allow =
      "accelerometer; autoplay; encrypted-media; gyroscope; picture-in-picture; fullscreen";
    player.referrerPolicy = "strict-origin-when-cross-origin";
    player.allowFullscreen = true;
    stage.replaceChildren(player);
    player.focus();
  });
});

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
