(() => {
  "use strict";

  const menuButton = document.querySelector(".menu-toggle");
  const mobileNav = document.getElementById("mobileNav");

  if (menuButton && mobileNav) {
    menuButton.addEventListener("click", () => {
      const isOpen = menuButton.getAttribute("aria-expanded") === "true";
      menuButton.setAttribute("aria-expanded", String(!isOpen));
      mobileNav.hidden = isOpen;
    });
    mobileNav.querySelectorAll("a").forEach((link) => {
      link.addEventListener("click", () => {
        mobileNav.hidden = true;
        menuButton.setAttribute("aria-expanded", "false");
      });
    });
  }

  const globalSearch = document.getElementById("globalSearch");
  const globalSearchInput = document.getElementById("globalSearchInput");

  function runSearch(query) {
    const value = query.trim();
    if (!value) {
      if (globalSearchInput) globalSearchInput.focus();
      return;
    }

    const searchable = [...document.querySelectorAll("[data-searchable]")];
    const normalized = value.toLocaleLowerCase("ru");
    const match = searchable.find((element) => {
      const content = (element.dataset.searchable || "") + " " + (element.textContent || "");
      return content.toLocaleLowerCase("ru").includes(normalized);
    });

    if (match) {
      match.scrollIntoView({ behavior: "smooth", block: "center" });
      match.classList.add("search-highlight");
      window.setTimeout(() => match.classList.remove("search-highlight"), 1800);
      return;
    }

    document.getElementById("catalog")?.scrollIntoView({ behavior: "smooth" });
    if (globalSearchInput) {
      globalSearchInput.setCustomValidity("В демонстрационном каталоге нет точной позиции. Отправьте запрос специалисту — поиск по реальному ассортименту подключим после наполнения базы.");
      globalSearchInput.reportValidity();
      globalSearchInput.addEventListener("input", () => globalSearchInput.setCustomValidity(""), { once: true });
    }
  }

  globalSearch?.addEventListener("submit", (event) => {
    event.preventDefault();
    runSearch(globalSearchInput?.value || "");
  });

  document.querySelectorAll("[data-search-term]").forEach((button) => {
    button.addEventListener("click", () => {
      const term = button.getAttribute("data-search-term") || "";
      if (globalSearchInput) globalSearchInput.value = term;
      runSearch(term);
    });
  });

  const wagnerTabs = [...document.querySelectorAll("[data-wagner-tab]")];
  const wagnerPanels = {
    powder: document.getElementById("wagnerPowder"),
    liquid: document.getElementById("wagnerLiquid")
  };

  wagnerTabs.forEach((tab) => {
    tab.addEventListener("click", () => {
      const selected = tab.dataset.wagnerTab;
      wagnerTabs.forEach((item) => {
        const active = item === tab;
        item.classList.toggle("is-active", active);
        item.setAttribute("aria-selected", String(active));
      });
      Object.entries(wagnerPanels).forEach(([key, panel]) => {
        if (panel) {
          panel.hidden = key !== selected;
          panel.classList.toggle("is-active", key === selected);
        }
      });
    });
  });

  const maskingForm = document.getElementById("maskingForm");
  const finderResult = document.getElementById("finderResult");

  maskingForm?.addEventListener("submit", (event) => {
    event.preventDefault();
    const formData = new FormData(maskingForm);
    const summary = [
      "Параметры запроса на подбор маскировки:",
      "Что маскируем: " + (formData.get("shape") || "не указано"),
      "Размер / диаметр: " + (formData.get("diameter") || "не указан") + " мм",
      "Температура: " + (formData.get("temperature") || "не указана"),
      "Процесс: " + (formData.get("process") || "не указан"),
      "",
      "Это предварительные параметры, не автоматическое назначение конкретного изделия."
    ].join("\n");

    if (finderResult) {
      finderResult.textContent = summary;
      finderResult.hidden = false;
    }

    const topic = document.getElementById("contactTopic");
    if (topic) topic.value = "Маскировочная продукция";
    const message = document.getElementById("contactMessage");
    if (message) message.value = summary;
  });

  const contactForm = document.getElementById("contactForm");
  const contactFeedback = document.getElementById("contactFeedback");
  contactForm?.addEventListener("submit", (event) => {
    event.preventDefault();
    if (contactFeedback) {
      contactFeedback.hidden = false;
      contactFeedback.scrollIntoView({ behavior: "smooth", block: "nearest" });
    }
  });
})();