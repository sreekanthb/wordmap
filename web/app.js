(() => {
  "use strict";

  const app = document.querySelector("#app");
  const searchInput = document.querySelector("#word-search");
  const suggestions = document.querySelector("#search-results");
  const homeLink = document.querySelector("[data-home-link]");
  const navigationStatus = document.querySelector("#navigation-status");
  const SVG_NS = "http://www.w3.org/2000/svg";

  let debounceTimer = null;
  let searchRequest = 0;
  let suggestionWords = [];
  let activeSuggestion = -1;
  let suggestionQuery = "";
  let routeRequest = 0;

  const element = (tag, className, text) => {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined) node.textContent = text;
    return node;
  };

  const svgElement = (tag, attributes = {}, text) => {
    const node = document.createElementNS(SVG_NS, tag);
    Object.entries(attributes).forEach(([name, value]) => node.setAttribute(name, String(value)));
    if (text !== undefined) node.textContent = text;
    return node;
  };

  const previewRun = () => new URLSearchParams(window.location.search).get("run");
  const withPreviewRun = (path) => {
    const run = previewRun();
    if (!run) return path;
    const url = new URL(path, window.location.origin);
    url.searchParams.set("run", run);
    return `${url.pathname}${url.search}`;
  };

  const api = async (path) => {
    const mappingPath = /^\/api\/(word|sense|category)\//.test(path)
      ? withPreviewRun(path) : path;
    const response = await fetch(mappingPath, { headers: { Accept: "application/json" } });
    if (!response.ok) {
      let message = "VocabNav could not complete the request.";
      let code = "request_failed";
      try {
        const body = await response.json();
        message = body.error?.message || message;
        code = body.error?.code || code;
      } catch (_) {
        // Keep the stable fallback when a non-JSON infrastructure error occurs.
      }
      const error = new Error(message);
      error.status = response.status;
      error.code = code;
      throw error;
    }
    return response.json();
  };

  const wordUrl = (word, senseId = null) => {
    const path = `/word/${encodeURIComponent(word)}`;
    return withPreviewRun(senseId ? `${path}?sense=${encodeURIComponent(senseId)}` : path);
  };

  const categoryUrl = (id, page = 1) => withPreviewRun(
    `/category/${encodeURIComponent(id)}${page > 1 ? `?page=${page}` : ""}`);

  const followLocalLink = (event) => {
    if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    navigate(event.currentTarget.getAttribute("href"));
  };

  const closeSuggestions = () => {
    window.clearTimeout(debounceTimer);
    searchRequest += 1;
    suggestionWords = [];
    suggestionQuery = "";
    activeSuggestion = -1;
    suggestions.replaceChildren();
    suggestions.hidden = true;
    searchInput.setAttribute("aria-expanded", "false");
    searchInput.removeAttribute("aria-activedescendant");
  };

  const setActiveSuggestion = (index) => {
    const options = [...suggestions.querySelectorAll(".suggestion")];
    options.forEach((option) => {
      option.classList.remove("is-active");
      option.setAttribute("aria-selected", "false");
    });
    if (!options.length) return;
    activeSuggestion = (index + options.length) % options.length;
    const active = options[activeSuggestion];
    active.classList.add("is-active");
    active.setAttribute("aria-selected", "true");
    active.scrollIntoView({ block: "nearest" });
    searchInput.setAttribute("aria-activedescendant", active.id);
  };

  const navigate = (url, { replace = false } = {}) => {
    closeSuggestions();
    if (replace) history.replaceState({}, "", url);
    else history.pushState({}, "", url);
    route();
  };

  const chooseWord = (word) => navigate(wordUrl(word));

  const renderSuggestions = (words, query) => {
    suggestionWords = words;
    suggestionQuery = query;
    activeSuggestion = -1;
    searchInput.removeAttribute("aria-activedescendant");
    suggestions.replaceChildren();
    words.forEach((word, index) => {
      const option = element("button", "suggestion", word);
      option.type = "button";
      option.tabIndex = -1;
      option.id = `suggestion-${index}`;
      option.setAttribute("role", "option");
      option.setAttribute("aria-selected", "false");
      option.addEventListener("mousedown", (event) => event.preventDefault());
      option.addEventListener("click", () => chooseWord(word));
      suggestions.append(option);
    });
    suggestions.hidden = words.length === 0;
    searchInput.setAttribute("aria-expanded", String(words.length > 0));
  };

  const runSearch = async () => {
    const query = searchInput.value.trim();
    const request = ++searchRequest;
    if (!query) {
      closeSuggestions();
      return;
    }
    try {
      const data = await api(`/api/search?q=${encodeURIComponent(query)}`);
      if (request !== searchRequest || searchInput.value.trim() !== query) return;
      renderSuggestions(data.results.map((result) => result.word), query);
    } catch (_) {
      if (request === searchRequest) closeSuggestions();
    }
  };

  searchInput.addEventListener("input", () => {
    closeSuggestions();
    debounceTimer = window.setTimeout(runSearch, 160);
  });

  searchInput.addEventListener("keydown", (event) => {
    if (event.key === "ArrowDown" && suggestionWords.length) {
      event.preventDefault();
      setActiveSuggestion(activeSuggestion + 1);
    } else if (event.key === "ArrowUp" && suggestionWords.length) {
      event.preventDefault();
      setActiveSuggestion(activeSuggestion < 0 ? suggestionWords.length - 1 : activeSuggestion - 1);
    } else if (event.key === "Enter") {
      event.preventDefault();
      const query = searchInput.value.trim();
      const selected = suggestionQuery === query && activeSuggestion >= 0
        ? suggestionWords[activeSuggestion]
        : suggestionWords.find((word) => word.toLocaleLowerCase() === query.toLocaleLowerCase()) || query;
      if (selected) chooseWord(selected);
    } else if (event.key === "Escape") {
      closeSuggestions();
    }
  });

  searchInput.addEventListener("focus", () => {
    if (searchInput.value.trim()) runSearch();
  });
  searchInput.addEventListener("blur", () => window.setTimeout(() => {
    if (document.activeElement !== searchInput) closeSuggestions();
  }, 120));

  homeLink.addEventListener("click", (event) => {
    event.preventDefault();
    navigate(withPreviewRun("/"));
  });

  const renderPreviewNotice = () => {
    const run = previewRun();
    if (!run) return null;
    const notice = element("p", "run-preview-notice", `Previewing mapping run ${run} · Incomplete data`);
    const exit = element("a", "run-preview-exit", "Return to active map");
    exit.href = "/";
    exit.addEventListener("click", followLocalLink);
    notice.append(" · ", exit);
    return notice;
  };

  const renderHome = () => {
    document.body.className = "home-mode";
    document.title = "VocabNav";
    app.replaceChildren();
    const previewNotice = renderPreviewNotice();
    if (previewNotice) app.append(previewNotice);
    app.removeAttribute("aria-busy");
    searchInput.value = "";
    searchInput.placeholder = "Search for a word…";
    if (navigationStatus) navigationStatus.textContent = "";
    window.setTimeout(() => searchInput.focus(), 0);
  };

  const renderLoading = () => {
    document.body.className = "word-mode";
    app.replaceChildren(element("p", "loading-state", "Mapping this word…"));
  };

  const renderError = (message, title = "Unable to load this word") => {
    document.body.className = "word-mode";
    document.title = `${title} · VocabNav`;
    const region = element("section", "error-state");
    region.append(element("h1", "", title), element("p", "", message));
    app.replaceChildren(region);
    app.removeAttribute("aria-busy");
    if (navigationStatus) navigationStatus.textContent = "";
    searchInput.placeholder = "Search VocabNav…";
    searchInput.focus({ preventScroll: true });
    searchInput.select();
  };

  const renderBreadcrumb = (categories, currentCategoryId = null, currentWord = null) => {
    const breadcrumb = element("nav", "breadcrumb");
    breadcrumb.setAttribute("aria-label", "Category path");
    const normalizeLabel = (value) => value.trim().toLocaleLowerCase().replace(/[_-]+/g, " ").replace(/\s+/g, " ");
    const finalCategoryRepeatsWord = currentWord && categories.length
      && normalizeLabel(categories[categories.length - 1].name) === normalizeLabel(currentWord);
    const visibleCategories = finalCategoryRepeatsWord ? categories.slice(0, -1) : categories;
    visibleCategories.forEach((category, index) => {
      if (index) {
        const separator = element("span", "breadcrumb-separator", "›");
        separator.setAttribute("aria-hidden", "true");
        breadcrumb.append(separator);
      }
      const link = element("a", "breadcrumb-link", category.name);
      link.href = categoryUrl(category.id);
      if (category.id === currentCategoryId) link.setAttribute("aria-current", "page");
      link.addEventListener("click", followLocalLink);
      breadcrumb.append(link);
    });
    if (currentWord) {
      if (visibleCategories.length) {
        const separator = element("span", "breadcrumb-separator", "›");
        separator.setAttribute("aria-hidden", "true");
        breadcrumb.append(separator);
      }
      const current = element("span", "breadcrumb-current", currentWord);
      current.setAttribute("aria-current", "page");
      breadcrumb.append(current);
    }
    return breadcrumb;
  };

  const senseClassification = (sense) => {
    const path = sense.categoryPath || [];
    const classificationIndex = path.length > 1 ? path.length - 2 : path.length - 1;
    return path[classificationIndex] || "Unclassified";
  };

  const sensePrefix = (sense) => {
    const partOfSpeech = sense.partOfSpeech ? ` · ${sense.partOfSpeech}` : "";
    return `${senseClassification(sense)}${partOfSpeech}`;
  };

  const appendSenseText = (container, sense) => {
    container.append(
      element("span", "sense-prefix", sensePrefix(sense)),
      element("span", "sense-gloss", sense.gloss),
    );
  };

  const renderSenseContext = (wordData, currentSenseId) => {
    const panel = element("section", "sense-panel");
    panel.setAttribute("aria-label", `Meanings of ${wordData.word}`);
    const options = element("div", "sense-options");
    wordData.senses.forEach((sense) => {
      const button = element("button", "sense-option");
      button.type = "button";
      button.title = sense.gloss;
      button.setAttribute("aria-label", `${sensePrefix(sense)}: ${sense.gloss}`);
      if (sense.id === currentSenseId) button.setAttribute("aria-current", "true");
      appendSenseText(button, sense);
      button.addEventListener("click", () => {
        navigate(wordUrl(wordData.word, sense.id));
      });
      options.append(button);
    });
    panel.append(options);
    return panel;
  };

  const boxesOverlap = (left, right, padding = 12) =>
    left.x - padding < right.x + right.width &&
    left.x + left.width + padding > right.x &&
    left.y - padding < right.y + right.height &&
    left.y + left.height + padding > right.y;

  const nodeWidth = (word, focal = false) => {
    return Math.max(focal ? 144 : 104, 42 + word.length * (focal ? 13 : 8));
  };

  const directionTheme = (direction, index) => {
    const themes = [
      { line: "#f3bf34", soft: "#fff4cf", text: "#6d4b02", node: "#f7c84f", strong: "#df9f10" },
      { line: "#65a8f5", soft: "#e9f3ff", text: "#1f5fa9", node: "#67aaf4", strong: "#317dd7" },
      { line: "#ef7586", soft: "#ffeaed", text: "#a42d40", node: "#ed7888", strong: "#d4495e" },
      { line: "#69c98c", soft: "#e7f8ed", text: "#247447", node: "#72ce95", strong: "#3ca769" },
      { line: "#62c7c4", soft: "#e5f8f7", text: "#14736f", node: "#62c6c4", strong: "#319e9c" },
      { line: "#a388f4", soft: "#f0ebff", text: "#6041be", node: "#a389ef", strong: "#7556d6" },
    ];
    const themedIndex = {
      intensity: 0,
      valence: 1,
      duration: 2,
      persistence: 2,
      "social-context": 3,
      formality: 4,
      "related-state": 5,
    }[direction.id] ?? index % themes.length;
    const theme = themes[themedIndex];
    return {
      ...theme,
      style: `--direction-line:${theme.line};--direction-soft:${theme.soft};--direction-text:${theme.text};--direction-node:${theme.node};--direction-strong:${theme.strong};`,
    };
  };

  const directionPoleLabel = (directionName, poleLabel) => {
    const direction = directionName.trim();
    const pole = (poleLabel || "").trim().replaceAll("-", " ");
    if (!pole || pole.toLocaleLowerCase() === direction.toLocaleLowerCase()) return direction;
    // Generic comparatives need the dimension name to carry meaning. Authored
    // phrases such as "more injustice specific" are already complete.
    const label = pole.includes(" ") ? pole : `${pole} ${direction.toLocaleLowerCase()}`;
    return label.charAt(0).toLocaleUpperCase() + label.slice(1);
  };

  // A branch is one smooth path through its ordered nodes. Unlike drawing a
  // fresh curve for every pair, this retains a continuous visual route.
  const smoothBranchPath = (points) => {
    if (points.length < 2) return "";
    if (points.length === 2) return `M ${points[0].x} ${points[0].y} L ${points[1].x} ${points[1].y}`;
    let path = `M ${points[0].x} ${points[0].y}`;
    for (let index = 0; index < points.length - 1; index += 1) {
      const previous = points[index - 1] || points[index];
      const current = points[index];
      const next = points[index + 1];
      const after = points[index + 2] || next;
      const controlOne = {
        x: current.x + (next.x - previous.x) / 6,
        y: current.y + (next.y - previous.y) / 6,
      };
      const controlTwo = {
        x: next.x - (after.x - current.x) / 6,
        y: next.y - (after.y - current.y) / 6,
      };
      path += ` C ${controlOne.x} ${controlOne.y} ${controlTwo.x} ${controlTwo.y} ${next.x} ${next.y}`;
    }
    return path;
  };

  // Pure, deterministic ordinal layout: API order controls radial distance;
  // geometry never claims more precision than the ranking data provides.
  const layoutSemanticCompass = (senseData, compact = false, chosenDirectionId = null) => {
    const center = { x: 0, y: 0 };
    const limit = compact ? 4 : 6;
    const available = senseData.directions.filter((direction) => direction.lower.length || direction.higher.length);
    let directions = available.slice(0, limit);
    const chosen = available.find((direction) => direction.id === chosenDirectionId);
    if (chosen && !directions.some((direction) => direction.id === chosen.id)) {
      directions = [...directions.slice(0, Math.max(0, limit - 1)), chosen];
    }

    const focalWidth = nodeWidth(senseData.sense.word, true);
    const placed = [{ x: -focalWidth / 2, y: -36, width: focalWidth, height: 72 }];
    const nodes = [];
    const axes = [];
    const occupiedAngles = [];
    const candidateAngles = [-90, 180, 0, 90, -45, 135, 45, -135,
      -67.5, 112.5, 22.5, -157.5, -22.5, 157.5, 67.5, -112.5].map((angle) => angle * Math.PI / 180);
    const angularDistance = (a, b) => Math.acos(Math.max(-1, Math.min(1, Math.cos(a - b))));

    // Lay out paired axes before one-sided spokes to leave their opposite poles free.
    const placementOrder = [...directions].sort((left, right) =>
      Number(Boolean(right.lower.length && right.higher.length)) -
      Number(Boolean(left.lower.length && left.higher.length)));
    placementOrder.forEach((direction) => {
      const theme = directionTheme(direction, available.indexOf(direction));
      const hasLower = direction.lower.length > 0;
      const hasHigher = direction.higher.length > 0;
      const bipolar = hasLower && hasHigher;
      // Reserve both poles together so no other direction reuses that line.
      const angle = candidateAngles.reduce((best, candidate) => {
        const poles = bipolar ? [candidate, candidate + Math.PI]
          : [hasHigher ? candidate : candidate + Math.PI];
        const clearance = Math.min(Math.PI, ...poles.flatMap((pole) =>
          occupiedAngles.map((occupied) => angularDistance(pole, occupied))));
        return clearance > best.clearance + 0.001 ? { angle: candidate, clearance } : best;
      }, { angle: -Math.PI / 2, clearance: -1 }).angle;
      const sides = [];
      if (hasHigher) {
        sides.push({
          neighbors: direction.higher,
          angle,
          side: "higher",
          poleLabel: direction.highLabel || direction.name,
          axisLabel: directionPoleLabel(direction.name, direction.highLabel || direction.name),
        });
      }
      if (hasLower) {
        sides.push({
          neighbors: direction.lower,
          angle: angle + Math.PI,
          side: "lower",
          poleLabel: direction.lowLabel || direction.name,
          axisLabel: directionPoleLabel(direction.name, direction.lowLabel || direction.name),
        });
      }
      occupiedAngles.push(...sides.map((side) => side.angle));

      const axisSides = sides.map((side, sideIndex) => {
        const branch = `${direction.id}:${side.side}`;
        const directionIndex = available.indexOf(direction);
        const fanBend = (sideIndex % 2 === 0 ? 1 : -1) * (30 + (directionIndex % 3) * 9);
        const branchPoint = (distance) => {
          const alongX = Math.cos(side.angle) * distance;
          const alongY = Math.sin(side.angle) * distance;
          const curveAmount = fanBend * (1 - Math.exp(-distance / 170));
          return {
            x: alongX - Math.sin(side.angle) * curveAmount,
            y: alongY + Math.cos(side.angle) * curveAmount,
          };
        };
        let lastDistance = 0;
        const laidOutNodes = side.neighbors.map((neighbor, rank) => {
          let distance = rank === 0 ? (compact ? 120 : 142) : lastDistance + (compact ? 76 : 86);
          const widthForNode = nodeWidth(neighbor.word);
          const heightForNode = 52;
          let box;
          for (;;) {
            const point = branchPoint(distance);
            const x = point.x;
            const y = point.y;
            box = {
              x: x - widthForNode / 2,
              y: y - heightForNode / 2,
              width: widthForNode,
              height: heightForNode,
            };
            if (!placed.some((other) => boxesOverlap(box, other))) break;
            distance += 12;
          }
          lastDistance = distance;
          placed.push(box);
          const item = {
            ...neighbor,
            x: box.x + box.width / 2,
            y: box.y + box.height / 2,
            width: box.width,
            height: box.height,
            direction,
            side: side.side,
            poleLabel: side.poleLabel,
            axisLabel: side.axisLabel,
            branch,
            rank,
            dotRadius: rank === 0 ? 10 : rank === 1 ? 8 : 6.5,
            labelAnchor: Math.cos(side.angle) > 0.22 ? "start" : Math.cos(side.angle) < -0.22 ? "end" : "middle",
            labelOffset: Math.cos(side.angle) > 0.22 ? 18 : Math.cos(side.angle) < -0.22 ? -18 : 0,
            labelDy: Math.sin(side.angle) > 0.5 ? 23 : Math.sin(side.angle) < -0.5 ? -13 : 5,
            theme,
            key: `${direction.id}-${side.side}-${rank}`,
          };
          nodes.push(item);
          return item;
        });
        const lastNode = laidOutNodes.at(-1);
        const extent = Math.abs(Math.cos(side.angle)) * lastNode.width / 2 +
          Math.abs(Math.sin(side.angle)) * lastNode.height / 2;
        let labelDistance = lastDistance + extent + 46;
        const labelWidth = Math.max(72, side.axisLabel.length * 7.3 + 12);
        let labelBox;
        for (;;) {
          const point = branchPoint(labelDistance);
          labelBox = {
            x: point.x - labelWidth / 2,
            y: point.y - 20,
            width: labelWidth,
            height: 40,
          };
          if (!placed.some((other) => boxesOverlap(labelBox, other))) break;
          labelDistance += 12;
        }
        placed.push(labelBox);
        return {
          ...side,
          theme,
          fanBend,
          branch,
          nodes: laidOutNodes,
          labelX: labelBox.x + labelWidth / 2,
          labelY: labelBox.y + 13,
        };
      });
      axes.push({ direction, angle, sides: axisSides, theme });
    });

    // Symmetric bounds keep the focal sense centered, including at ranking extremes.
    const width = Math.ceil(Math.max(compact ? 700 : 980,
      ...placed.map((box) => 2 * (Math.max(Math.abs(box.x), Math.abs(box.x + box.width)) + 38))));
    const height = Math.ceil(Math.max(620,
      ...placed.map((box) => 2 * (Math.max(Math.abs(box.y), Math.abs(box.y + box.height)) + 38))));
    return { width, height, center, directions, available, axes, nodes, limit, focalWidth };
  };

  const activatePath = (svg, deltaPanel, focalWord, node) => {
    svg.classList.add("has-active-path");
    svg.querySelectorAll("[data-direction]").forEach((item) => {
      const onPath = item.dataset.branch === node.branch &&
        (!item.hasAttribute("data-rank") || Number(item.dataset.rank) <= node.rank);
      item.classList.toggle("is-path-active", onPath);
    });
    svg.querySelectorAll("[data-node-key]").forEach((item) => {
      item.classList.toggle("is-node-active", item.dataset.nodeKey === node.key);
    });

    const title = element("strong", "semantic-delta-title", `${focalWord} → ${node.word}`);
    const direction = element("span", "", node.axisLabel);
    deltaPanel.replaceChildren(title, direction);
    if (node.delta) deltaPanel.append(element("span", "", `Change: ${node.delta}`));
    deltaPanel.append(element("p", "semantic-delta-meaning", node.gloss));
    const explore = element("a", "delta-explore", `Explore ${node.word} →`);
    explore.href = wordUrl(node.word, node.senseId);
    explore.addEventListener("click", (event) => {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      navigate(explore.getAttribute("href"));
    });
    deltaPanel.append(explore);
    deltaPanel.hidden = false;
  };

  const clearActivePath = (svg, deltaPanel) => {
    svg.classList.remove("has-active-path");
    svg.querySelectorAll(".is-path-active, .is-node-active").forEach((item) => {
      item.classList.remove("is-path-active", "is-node-active");
    });
    deltaPanel.hidden = true;
  };

  const renderGraphNode = (svg, layer, layout, node, deltaPanel, focalWord) => {
    const link = svgElement("a", {
      href: wordUrl(node.word, node.senseId),
      class: "map-node-link",
      tabindex: "0",
      role: "link",
      "aria-label": `${node.word}, ${node.axisLabel}`,
      "data-direction": node.direction.id,
      "data-node-key": node.key,
      "data-branch": node.branch,
      "data-rank": node.rank,
      style: node.theme.style,
    });
    const group = svgElement("g", {
      class: "map-node neighbor-node",
      transform: `translate(${node.x} ${node.y})`,
    });
    group.append(
      svgElement("rect", {
        x: -node.width / 2,
        y: -node.height / 2,
        width: node.width,
        height: node.height,
        rx: 8,
      }),
      svgElement("text", { "text-anchor": "middle", dy: "0.35em" }, node.word),
    );
    link.append(group);

    const show = () => activatePath(svg, deltaPanel, focalWord, node);
    link.addEventListener("mouseenter", show);
    link.addEventListener("focus", show);
    link.addEventListener("blur", (event) => {
      if (!deltaPanel.contains(event.relatedTarget)) clearActivePath(svg, deltaPanel);
    });
    let touchPreview = false;
    link.addEventListener("pointerdown", (event) => {
      touchPreview = event.pointerType === "touch" && !link.classList.contains("is-node-active");
    });
    link.addEventListener("click", (event) => {
      if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      if (touchPreview) {
        touchPreview = false;
        show();
        return;
      }
      navigate(link.getAttribute("href"));
    });
    link.addEventListener("keydown", (event) => {
      if (event.key === " " || event.key === "Enter") {
        event.preventDefault();
        navigate(link.getAttribute("href"));
      }
    });
    layer.append(link);
  };

  const renderSemanticCompass = (senseData, chosenDirectionId = null) => {
    const compact = window.matchMedia("(max-width: 760px)").matches;
    const layout = layoutSemanticCompass(senseData, compact, chosenDirectionId);
    const shell = element("section", "map-shell");
    const toolbar = element("div", "map-toolbar");
    toolbar.append(element("h2", "map-title", "Semantic Compass"));
    const centerButton = element("button", "center-map", "Center map");
    centerButton.type = "button";
    toolbar.append(centerButton);
    const viewport = element("div", "map-viewport");
    viewport.setAttribute("aria-label", "Semantic map. Scroll or drag to explore.");
    const svg = svgElement("svg", {
      class: "semantic-map",
      viewBox: `${-layout.width / 2} ${-layout.height / 2} ${layout.width} ${layout.height}`,
      role: "group",
      "aria-label": `Semantic Compass for ${senseData.sense.word}, showing ${layout.directions.length} ${layout.directions.length === 1 ? "direction" : "directions"}`,
    });
    const deltaPanel = element("div", "semantic-delta");
    deltaPanel.setAttribute("aria-live", "polite");
    deltaPanel.hidden = true;

    const axisLayer = svgElement("g", { class: "axis-layer" });
    const edgeLayer = svgElement("g", { class: "edge-layer" });
    const nodeLayer = svgElement("g", { class: "node-layer" });

    layout.axes.forEach((axis) => {
      axis.sides.forEach((side) => {
        axisLayer.append(svgElement("text", {
          class: "axis-label",
          x: side.labelX,
          y: side.labelY + 5,
          "text-anchor": "middle",
          "data-direction": axis.direction.id,
          "data-branch": side.branch,
          style: axis.theme.style,
        }, side.axisLabel));
      });
      axis.sides.forEach((side) => {
        edgeLayer.append(
          svgElement("path", {
            class: "neighbor-edge",
            d: smoothBranchPath([layout.center, ...side.nodes]),
            "data-direction": axis.direction.id,
            "data-branch": side.branch,
            style: axis.theme.style,
          }),
        );
      });
    });

    const focus = svgElement("g", {
      class: "map-node focal-node",
      transform: `translate(${layout.center.x} ${layout.center.y})`,
    });
    focus.append(
      svgElement("rect", { x: -layout.focalWidth / 2, y: -34, width: layout.focalWidth, height: 68, rx: 10 }),
      svgElement("text", { "text-anchor": "middle", dy: "0.35em" }, senseData.sense.word),
    );
    nodeLayer.append(focus);
    layout.nodes.forEach((node) => {
      renderGraphNode(svg, nodeLayer, layout, node, deltaPanel, senseData.sense.word);
    });
    svg.append(axisLayer, edgeLayer, nodeLayer);
    viewport.append(svg);
    const footer = element("div", "map-footer");
    footer.append(element("p", "map-hint", compact
      ? "Drag to look around. Tap a word to inspect; tap again to explore."
      : "Follow a direction. Choose a word to make it your center."));
    footer.append(element("span", "map-scale", "Distance shows order, not a measured scale."));
    shell.append(toolbar, viewport, footer, deltaPanel);
    shell.addEventListener("mouseleave", () => {
      if (!shell.contains(document.activeElement)) clearActivePath(svg, deltaPanel);
    });
    viewport.addEventListener("click", (event) => {
      if (!event.target.closest("a")) clearActivePath(svg, deltaPanel);
    });
    if (!layout.directions.length) {
      const message = senseData.directions.length
        ? "No neighboring words have been mapped for this sense yet."
        : "No semantic map has been generated for this sense yet.";
      shell.append(element("p", "map-empty", message));
    }

    const summary = element("div", "visually-hidden");
    summary.append(element("h2", "", `Visible semantic directions for ${senseData.sense.word}`));
    const list = element("ul", "");
    layout.directions.forEach((direction) => {
      const poles = [[direction.lowLabel, direction.lower], [direction.highLabel, direction.higher]]
        .filter(([, neighbors]) => neighbors.length)
        .map(([label, neighbors]) => `${label}, nearest first: ${neighbors.map((neighbor) => neighbor.word).join(", ")}`);
      list.append(element("li", "", `${direction.name}. ${poles.join(". ")}`));
    });
    summary.append(list);
    shell.append(summary);

    if (layout.available.length > layout.limit) {
      const chooser = element("label", "direction-chooser");
      chooser.append(document.createTextNode("More directions"));
      const select = element("select", "");
      const placeholder = element("option", "", "Choose a direction…");
      placeholder.value = "";
      placeholder.disabled = true;
      placeholder.selected = !chosenDirectionId;
      select.append(placeholder);
      layout.available.forEach((direction) => {
        const option = element("option", "", direction.name);
        option.value = direction.id;
        option.selected = direction.id === chosenDirectionId;
        select.append(option);
      });
      select.addEventListener("change", () => {
        const replacement = renderSemanticCompass(senseData, select.value);
        shell.replaceWith(replacement);
        replacement.querySelector("select").focus({ preventScroll: true });
      });
      chooser.append(select);
      toolbar.insertBefore(chooser, centerButton);
    }
    bindMapViewport(shell, viewport, svg, layout, centerButton, () =>
      renderSemanticCompass(senseData, chosenDirectionId));
    svg.addEventListener("keydown", (event) => {
      if (event.key === "Escape") clearActivePath(svg, deltaPanel);
    });
    return shell;
  };

  // The Semantic Compass uses a centered, pannable SVG surface.
  const bindMapViewport = (shell, viewport, svg, layout, centerButton, rerender) => {
    const compact = window.matchMedia("(max-width: 760px)").matches;
    const centerMap = () => {
      viewport.scrollLeft = (viewport.scrollWidth - viewport.clientWidth) / 2;
      viewport.scrollTop = (viewport.scrollHeight - viewport.clientHeight) / 2;
    };
    const resizeMap = () => {
      const nowCompact = window.matchMedia("(max-width: 760px)").matches;
      if (nowCompact !== compact && shell.isConnected) {
        shell.replaceWith(rerender());
        return;
      }
      const scale = compact ? 1 : Math.max(0.86,
        Math.min(viewport.clientWidth / layout.width, viewport.clientHeight / layout.height));
      svg.style.width = `${Math.max(viewport.clientWidth, layout.width * scale)}px`;
      svg.style.height = `${Math.max(viewport.clientHeight, layout.height * scale)}px`;
      centerMap();
    };
    centerButton.addEventListener("click", centerMap);
    let drag = null;
    viewport.addEventListener("pointerdown", (event) => {
      if (event.target.closest("a") || event.button !== 0 || event.pointerType === "touch") return;
      drag = { x: event.clientX, y: event.clientY, left: viewport.scrollLeft, top: viewport.scrollTop };
      viewport.setPointerCapture(event.pointerId);
      viewport.classList.add("is-dragging");
    });
    viewport.addEventListener("pointermove", (event) => {
      if (!drag) return;
      viewport.scrollLeft = drag.left - (event.clientX - drag.x);
      viewport.scrollTop = drag.top - (event.clientY - drag.y);
    });
    const endDrag = () => { drag = null; viewport.classList.remove("is-dragging"); };
    viewport.addEventListener("pointerup", endDrag);
    viewport.addEventListener("lostpointercapture", endDrag);
    requestAnimationFrame(resizeMap);
    const observer = new ResizeObserver(resizeMap);
    observer.observe(viewport);
    // Disconnect when navigation replaces this map; no window listeners accumulate.
    const removalObserver = new MutationObserver(() => {
      if (!shell.isConnected) { observer.disconnect(); removalObserver.disconnect(); }
    });
    removalObserver.observe(app, { childList: true, subtree: true });
  };

  const renderCategoryMap = (data) => {
    const shell = element("section", "category-browser");
    shell.append(element("h2", "category-browser-title", `Words in ${data.category.name}`));
    if (!data.words.length) {
      shell.append(element("p", "category-empty", "No words have been assigned to this category yet."));
    } else {
      const grid = element("div", "category-grid");
      const positionMeaning = (card, meaning) => {
        const bounds = card.getBoundingClientRect();
        card.classList.toggle("meaning-align-right", bounds.left + meaning.offsetWidth > window.innerWidth - 16);
        card.classList.toggle("meaning-above",
          bounds.bottom + meaning.offsetHeight + 8 > window.innerHeight - 16 &&
          bounds.top > meaning.offsetHeight + 8);
      };
      data.words.forEach((word) => {
        const card = element("a", "category-card");
        card.href = wordUrl(word.word, word.senseId);
        card.setAttribute("aria-label", `${word.word}${word.partOfSpeech ? `, ${word.partOfSpeech}` : ""}: ${word.gloss}`);
        const firstLetter = word.word.trim().normalize("NFKD").match(/^[a-z]/i)?.[0].toUpperCase();
        const letterIndex = firstLetter ? firstLetter.charCodeAt(0) - 65 : 13;
        card.style.setProperty("--letter-hue", String(232 + letterIndex * 2));
        card.append(element("strong", "category-card-word", word.word));
        const meaning = element("span", "category-card-detail");
        if (word.partOfSpeech) meaning.append(element("span", "category-card-pos", word.partOfSpeech));
        meaning.append(element("span", "category-card-meaning", word.gloss));
        card.append(meaning);
        card.addEventListener("pointerenter", () => positionMeaning(card, meaning));
        card.addEventListener("focus", () => positionMeaning(card, meaning));
        card.addEventListener("pointerdown", (event) => {
          card.dataset.touchPointer = event.pointerType === "touch" ? "true" : "false";
        });
        card.addEventListener("click", (event) => {
          if (card.dataset.touchPointer === "true" && !card.classList.contains("is-revealed")) {
            event.preventDefault();
            grid.querySelectorAll(".category-card.is-revealed").forEach((open) => open.classList.remove("is-revealed"));
            positionMeaning(card, meaning);
            card.classList.add("is-revealed");
          } else {
            followLocalLink(event);
          }
          card.dataset.touchPointer = "false";
        });
        grid.append(card);
      });
      shell.append(grid);
    }
    return shell;
  };

  const renderCategoryPagination = (data) => {
    const pages = Math.max(1, Math.ceil(data.total / data.limit));
    const pagination = element("nav", "category-pagination");
    pagination.setAttribute("aria-label", "Category pages");
    const previous = element("button", "category-page-button", "<");
    previous.type = "button";
    previous.setAttribute("aria-label", "Previous page");
    previous.title = "Previous page";
    previous.disabled = data.page <= 1;
    previous.addEventListener("click", () => navigate(categoryUrl(data.category.id, data.page - 1)));
    const next = element("button", "category-page-button", ">");
    next.type = "button";
    next.setAttribute("aria-label", "Next page");
    next.title = "Next page";
    next.disabled = data.page >= pages;
    next.addEventListener("click", () => navigate(categoryUrl(data.category.id, data.page + 1)));
    pagination.append(previous, next);
    return pagination;
  };

  const renderCategory = (data) => {
    const urlPage = Number(new URLSearchParams(window.location.search).get("page") || 1);
    data.page = Number.isSafeInteger(data.page) && data.page > 0
      ? data.page : (Number.isSafeInteger(urlPage) && urlPage > 0 ? urlPage : 1);
    data.limit = Number.isSafeInteger(data.limit) && data.limit > 0 ? data.limit : 100;
    document.body.className = "word-mode";
    document.title = `${data.category.name} · Category · VocabNav`;
    searchInput.placeholder = "Search VocabNav…";
    const page = element("article", "word-page category-page");
    const previewNotice = renderPreviewNotice();
    if (previewNotice) page.append(previewNotice);
    page.append(element("h1", "visually-hidden", `${data.category.name} category`));
    const header = element("header", "sense-context");
    header.append(renderBreadcrumb(data.categoryPath, data.category.id));
    const first = data.total ? (data.page - 1) * data.limit + 1 : 0;
    const last = data.total ? first + data.words.length - 1 : 0;
    const count = `Showing ${first}–${last} of ${data.total} ${data.total === 1 ? "word" : "words"}`;
    const controls = element("div", "category-page-controls");
    controls.append(element("p", "category-count", count), renderCategoryPagination(data));
    header.append(controls);
    page.append(header, renderCategoryMap(data));
    app.replaceChildren(page);
    app.focus({ preventScroll: true });
    window.scrollTo({ top: 0, behavior: "auto" });
  };

  const renderWord = (wordData, senseData) => {
    document.body.className = "word-mode";
    document.title = `${senseData.sense.word} · VocabNav`;
    searchInput.placeholder = "Search VocabNav…";

    const page = element("article", "word-page");
    const previewNotice = renderPreviewNotice();
    if (previewNotice) page.append(previewNotice);
    const header = element("header", "sense-context");
    header.append(element("h1", "visually-hidden", senseData.sense.word));
    header.append(renderBreadcrumb(senseData.categoryPath, null, senseData.sense.word));
    page.append(header);
    const workspace = element("div", "word-workspace");
    workspace.append(renderSemanticCompass(senseData), renderSenseContext(wordData, senseData.sense.id));
    page.append(workspace);
    app.replaceChildren(page);
    app.focus({ preventScroll: true });
    window.scrollTo({ top: 0, behavior: "auto" });
  };

  const loadWord = async (word, requestedSenseId, request) => {
    app.setAttribute("aria-busy", "true");
    if (navigationStatus) navigationStatus.textContent = `Opening ${word}…`;
    const currentPage = app.querySelector(".word-page");
    if (currentPage) {
      currentPage.classList.add("is-loading");
      currentPage.setAttribute("aria-busy", "true");
    } else {
      renderLoading();
    }
    try {
      const wordData = await api(`/api/word/${encodeURIComponent(word)}`);
      if (request !== routeRequest) return;
      const validSense = wordData.senses.some((sense) => sense.id === requestedSenseId);
      const senseId = validSense ? requestedSenseId : wordData.defaultSenseId;
      const senseData = await api(`/api/sense/${encodeURIComponent(senseId)}`);
      if (request !== routeRequest) return;
      if (requestedSenseId && !validSense) {
        history.replaceState({}, "", wordUrl(wordData.word));
      }
      if (searchInput.value === word) searchInput.value = wordData.word;
      app.removeAttribute("aria-busy");
      if (navigationStatus) navigationStatus.textContent = "";
      renderWord(wordData, senseData);
    } catch (error) {
      if (request !== routeRequest) return;
      if (error.code === "word_not_found") {
        renderError(`No VocabNav entry found for “${word}”.`, "No entry found");
      } else {
        renderError(error.message);
      }
    }
  };

  const route = () => {
    const request = ++routeRequest;
    closeSuggestions();
    const categoryMatch = window.location.pathname.match(/^\/category\/([^/]+)\/?$/);
    if (categoryMatch) {
      let categoryId;
      try {
        categoryId = decodeURIComponent(categoryMatch[1]);
      } catch (_) {
        renderError("The category URL is malformed.", "Invalid category link");
        return;
      }
      searchInput.value = "";
      const page = new URLSearchParams(window.location.search).get("page") || "1";
      loadCategory(categoryId, page, request);
      return;
    }
    const match = window.location.pathname.match(/^\/word\/([^/]+)\/?$/);
    if (!match) {
      renderHome();
      return;
    }
    let word;
    try {
      word = decodeURIComponent(match[1]);
    } catch (_) {
      renderError("The word URL is malformed.", "Invalid word link");
      return;
    }
    searchInput.value = word;
    searchInput.placeholder = "Search VocabNav…";
    const senseId = new URLSearchParams(window.location.search).get("sense");
    loadWord(word, senseId, request);
  };

  const loadCategory = async (id, page, request) => {
    app.setAttribute("aria-busy", "true");
    navigationStatus.textContent = "Opening category…";
    const currentPage = app.querySelector(".word-page");
    if (currentPage) currentPage.classList.add("is-loading");
    else renderLoading();
    try {
      const data = await api(`/api/category/${encodeURIComponent(id)}?page=${encodeURIComponent(page)}`);
      if (request !== routeRequest) return;
      app.removeAttribute("aria-busy");
      navigationStatus.textContent = "";
      renderCategory(data);
    } catch (error) {
      if (request !== routeRequest) return;
      renderError(error.message, error.code === "category_not_found" ? "Category not found" : "Unable to load this category");
    }
  };

  window.addEventListener("popstate", route);
  route();
})();
