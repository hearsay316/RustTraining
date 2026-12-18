(function () {
  // Shared by every book that has a Chinese edition: the Chinese pages sit in
  // "zh/" next to the English ones and use the same chapter file names.
  function getInfo() {
    var path = window.location.pathname;
    var chapter = path.slice(path.lastIndexOf("/") + 1) || "index.html";
    var dir = path.slice(0, path.lastIndexOf("/") + 1);

    if (dir.slice(-4) === "/zh/") {
      return {
        current: "zh",
        enHref: "../" + chapter,
        zhHref: chapter,
      };
    }

    return {
      current: "en",
      enHref: chapter,
      zhHref: "zh/" + chapter,
    };
  }

  function addSwitcher() {
    // mdBook 0.5 puts the icon buttons in "#mdbook-menu-bar .right-buttons";
    // "#menu-bar" is the menu bar of older mdBook versions.
    var menu =
      document.querySelector("#mdbook-menu-bar .right-buttons") ||
      document.getElementById("menu-bar");
    if (!menu || document.querySelector(".language-switcher")) {
      return;
    }

    var info = getInfo();
    var switcher = document.createElement("div");
    switcher.className = "language-switcher";
    switcher.innerHTML =
      '<a class="' + (info.current === "en" ? "active" : "") + '" href="' + info.enHref + '">EN</a>' +
      '<a class="' + (info.current === "zh" ? "active" : "") + '" href="' + info.zhHref + '">中文</a>';

    menu.appendChild(switcher);
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", addSwitcher);
  } else {
    addSwitcher();
  }
})();
