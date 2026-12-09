"use strict";

document.querySelectorAll("[data-filter-section]").forEach((section) => {
  const controls = section.querySelector("[data-controls]");
  const cards = [...section.querySelectorAll("[data-resource]")];
  const search = section.querySelector("[data-search]");
  const filters = [...section.querySelectorAll("[data-filter]")];
  const count = section.querySelector("[data-count]");
  const empty = section.querySelector("[data-empty]");
  if (!controls || !search || !count || !empty) return;
  controls.hidden = false;
  const texts = cards.map((card) => card.textContent.toLocaleLowerCase());
  const update = () => {
    const query = search.value.trim().toLocaleLowerCase();
    let visible = 0;
    cards.forEach((card, index) => {
      const matches =
        texts[index].includes(query) &&
        filters.every(
          (filter) =>
            !filter.value ||
            card.dataset[filter.dataset.filter] === filter.value,
        );
      card.hidden = !matches;
      if (matches) visible += 1;
    });
    count.textContent = `${visible} ${count.dataset.suffix}`;
    empty.hidden = visible !== 0;
  };
  search.addEventListener("input", update);
  filters.forEach((filter) => filter.addEventListener("change", update));
  update();
});

document.querySelectorAll("[data-video]").forEach((stage) => {
  const button = stage.querySelector("[data-play]");
  if (!button || !/^[\w-]{11}$/.test(stage.dataset.video)) return;
  button.hidden = false;
  button.addEventListener(
    "click",
    () => {
      const player = document.createElement("iframe");
      player.src = `https://www.youtube-nocookie.com/embed/${stage.dataset.video}?autoplay=1&rel=0`;
      player.title = stage.dataset.title;
      player.allow =
        "accelerometer; autoplay; encrypted-media; gyroscope; picture-in-picture; fullscreen";
      player.referrerPolicy = "strict-origin-when-cross-origin";
      player.allowFullscreen = true;
      stage.replaceChildren(player);
      player.focus();
    },
    { once: true },
  );
});

const archive = document.querySelector("[data-archived]");
if (archive)
  document.querySelectorAll("[data-event]").forEach((event) => {
    const end = Date.parse(event.dataset.end);
    if (Number.isFinite(end) && end < Date.now()) archive.append(event);
  });
