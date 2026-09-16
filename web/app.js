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

  const api = async (path) => {
    const response = await fetch(path, { headers: { Accept: "application/json" } });
    if (!response.ok) {
      let message = "WordMap could not complete the request.";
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
    return senseId ? `${path}?sense=${encodeURIComponent(senseId)}` : path;
  };

  const categoryUrl = (id) => `/category/${encodeURIComponent(id)}`;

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
    navigate("/");
  });

  const renderHome = () => {
    document.body.className = "home-mode";
    document.title = "WordMap";
    app.replaceChildren();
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
    document.title = `${title} · WordMap`;
    const region = element("section", "error-state");
    region.append(element("h1", "", title), element("p", "", message));
    app.replaceChildren(region);
    app.removeAttribute("aria-busy");
    if (navigationStatus) navigationStatus.textContent = "";
    searchInput.placeholder = "Search WordMap…";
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
    const currentIndex = Math.max(0, wordData.senses.findIndex((sense) => sense.id === currentSenseId));
    const currentSense = wordData.senses[currentIndex];
    if (wordData.senses.length === 1) {
      const context = element("div", "current-sense");
      appendSenseText(context, currentSense);
      return context;
    }

    const selector = element("details", "sense-selector");
    const summary = element("summary", "sense-selector-summary");
    summary.setAttribute("aria-label", `Selected meaning: ${sensePrefix(currentSense)}, ${currentSense.gloss}`);
    appendSenseText(summary, currentSense);
    selector.append(summary);

    const options = element("div", "sense-options");
    options.setAttribute("role", "group");
    options.setAttribute("aria-label", `Meanings of ${wordData.word}`);
    wordData.senses.forEach((sense) => {
      const button = element("button", "sense-option");
      button.type = "button";
      button.title = sense.gloss;
      button.setAttribute("aria-label", `${sensePrefix(sense)}: ${sense.gloss}`);
      if (sense.id === currentSenseId) button.setAttribute("aria-current", "true");
      appendSenseText(button, sense);
      button.addEventListener("click", () => {
        selector.open = false;
        navigate(wordUrl(wordData.word, sense.id));
      });
      options.append(button);
    });
    selector.append(options);
    return selector;
  };

  const boxesOverlap = (left, right, padding = 12) =>
    left.x - padding < right.x + right.width &&
    left.x + left.width + padding > right.x &&
    left.y - padding < right.y + right.height &&
    left.y + left.height + padding > right.y;

  const nodeWidth = (word, focal = false) => {
    return Math.max(focal ? 144 : 104, 42 + word.length * (focal ? 13 : 8));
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
        });
      }
      if (hasLower) {
        sides.push({
          neighbors: direction.lower,
          angle: angle + Math.PI,
          side: "lower",
          poleLabel: direction.lowLabel || direction.name,
        });
      }
      occupiedAngles.push(...sides.map((side) => side.angle));

      const axisSides = sides.map((side) => {
        const branch = `${direction.id}:${side.side}`;
        let lastDistance = 0;
        const laidOutNodes = side.neighbors.map((neighbor, rank) => {
          let distance = rank === 0 ? (compact ? 120 : 142) : lastDistance + (compact ? 76 : 86);
          const widthForNode = nodeWidth(neighbor.word);
          const heightForNode = 52;
          let box;
          for (;;) {
            const x = center.x + Math.cos(side.angle) * distance;
            const y = center.y + Math.sin(side.angle) * distance;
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
            branch,
            rank,
            key: `${direction.id}-${side.side}-${rank}`,
          };
          nodes.push(item);
          return item;
        });
        const lastNode = laidOutNodes.at(-1);
        const extent = Math.abs(Math.cos(side.angle)) * lastNode.width / 2 +
          Math.abs(Math.sin(side.angle)) * lastNode.height / 2;
        let labelDistance = lastDistance + extent + 46;
        const labelWidth = Math.max(direction.name.length * 7.3, side.poleLabel.length * 7.1) + 12;
        let labelBox;
        for (;;) {
          labelBox = {
            x: Math.cos(side.angle) * labelDistance - labelWidth / 2,
            y: Math.sin(side.angle) * labelDistance - 20,
            width: labelWidth,
            height: 40,
          };
          if (!placed.some((other) => boxesOverlap(labelBox, other))) break;
          labelDistance += 12;
        }
        placed.push(labelBox);
        return {
          ...side,
          branch,
          nodes: laidOutNodes,
          endX: Math.cos(side.angle) * (labelDistance - 30),
          endY: Math.sin(side.angle) * (labelDistance - 30),
          labelX: labelBox.x + labelWidth / 2,
          labelY: labelBox.y + 13,
        };
      });
      axes.push({ direction, angle, sides: axisSides });
    });

    // Symmetric bounds keep the focal sense centered, including at ranking extremes.
    const width = Math.ceil(Math.max(compact ? 700 : 980,
      ...placed.map((box) => 2 * (Math.max(Math.abs(box.x), Math.abs(box.x + box.width)) + 38))));
    const height = Math.ceil(Math.max(620,
      ...placed.map((box) => 2 * (Math.max(Math.abs(box.y), Math.abs(box.y + box.height)) + 38))));
    return { width, height, center, directions, available, axes, nodes, limit };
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
    const direction = element("span", "", `${node.direction.name} · ${node.poleLabel}`);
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
      "aria-label": `${node.word}, ${node.poleLabel} on ${node.direction.name}`,
      "data-direction": node.direction.id,
      "data-node-key": node.key,
      "data-branch": node.branch,
      "data-rank": node.rank,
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
        axisLayer.append(
          svgElement("line", {
            class: "semantic-axis",
            x1: layout.center.x,
            y1: layout.center.y,
            x2: side.endX,
            y2: side.endY,
            "data-direction": axis.direction.id,
            "data-branch": side.branch,
          }),
        );
        axisLayer.append(
          svgElement("text", {
            class: "axis-name",
            x: side.labelX,
            y: side.labelY,
            "text-anchor": "middle",
            "data-direction": axis.direction.id,
            "data-branch": side.branch,
          }, axis.direction.name),
          svgElement(
            "text",
            {
              class: "pole-label",
              x: side.labelX,
              y: side.labelY + 20,
              "text-anchor": "middle",
              "data-direction": axis.direction.id,
              "data-branch": side.branch,
            },
            side.poleLabel,
          ),
        );
      });
      axis.sides.forEach((side) => side.nodes.forEach((node, index) => {
        const previous = side.nodes[index - 1] || layout.center;
        edgeLayer.append(
          svgElement("line", {
            class: "neighbor-edge",
            x1: previous.x,
            y1: previous.y,
            x2: node.x,
            y2: node.y,
            "data-direction": node.direction.id,
            "data-node-key": node.key,
            "data-branch": node.branch,
            "data-rank": node.rank,
          }),
        );
      }));
    });

    const focusWidth = nodeWidth(senseData.sense.word, true);
    const focus = svgElement("g", {
      class: "map-node focal-node",
      transform: `translate(${layout.center.x} ${layout.center.y})`,
    });
    focus.append(
      svgElement("rect", { x: -focusWidth / 2, y: -34, width: focusWidth, height: 68, rx: 10 }),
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

  // Both sense and category maps use the same centered, pannable SVG surface.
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

  const categoryNodeWidth = (word) => Math.min(180, Math.max(66, 28 + word.length * 6.5));

  // Compact membership rings use label width rather than equal angular slots.
  // Position and distance remain deterministic layout choices, not semantics.
  const layoutCategoryMap = (data) => {
    const seen = new Set();
    const words = data.words.filter((word) => {
      if (seen.has(word.senseId)) return false;
      seen.add(word.senseId);
      return true;
    }).slice(0, 100);
    const focusWidth = nodeWidth(data.category.name, true);
    const focusHeight = 64;
    const nodeHeight = 36;
    const placed = [{ x: -focusWidth / 2, y: -focusHeight / 2, width: focusWidth, height: focusHeight }];
    const nodes = [];
    const rings = [];
    let offset = 0;
    let radius = Math.max(132, focusWidth / 2 + 68);
    let ringIndex = 0;
    while (offset < words.length) {
      const members = [];
      let memberWidth = 0;
      const minimumGap = 10;
      const circumference = 2 * Math.PI * radius;
      while (offset + members.length < words.length) {
        const word = words[offset + members.length];
        const width = categoryNodeWidth(word.word);
        if (members.length && memberWidth + width + minimumGap * (members.length + 1) > circumference - 12) break;
        members.push({ ...word, width });
        memberWidth += width;
      }
      if (!members.length) {
        const word = words[offset];
        members.push({ ...word, width: categoryNodeWidth(word.word) });
        memberWidth = members[0].width;
      }
      const rotation = -Math.PI / 2 + ringIndex * Math.PI * (3 - Math.sqrt(5));
      let ringNodes;
      for (;;) {
        const gap = (2 * Math.PI * radius - memberWidth) / members.length;
        let arc = gap / 2;
        ringNodes = members.map((word) => {
          const angle = rotation + (arc + word.width / 2) / radius;
          arc += word.width + gap;
          return {
            ...word,
            x: Math.cos(angle) * radius,
            y: Math.sin(angle) * radius,
            height: nodeHeight,
          };
        });
        const ringBoxes = ringNodes.map((node) => ({
          x: node.x - node.width / 2, y: node.y - node.height / 2, width: node.width, height: node.height,
        }));
        const collision = ringBoxes.some((box, index) =>
          [...placed, ...ringBoxes.slice(0, index)].some((other) => boxesOverlap(box, other, 6)));
        if (!collision) { placed.push(...ringBoxes); break; }
        radius += 8;
      }
      nodes.push(...ringNodes);
      rings.push(radius);
      offset += members.length;
      radius += 68;
      ringIndex += 1;
    }
    const width = Math.ceil(Math.max(760,
      ...placed.map((box) => 2 * (Math.max(Math.abs(box.x), Math.abs(box.x + box.width)) + 40))));
    const height = Math.ceil(Math.max(600,
      ...placed.map((box) => 2 * (Math.max(Math.abs(box.y), Math.abs(box.y + box.height)) + 40))));
    return { nodes, rings, width, height, focusWidth, focusHeight, nodeHeight };
  };

  const renderCategoryMap = (data) => {
    const layout = layoutCategoryMap(data);
    const shell = element("section", "map-shell category-map-shell");
    const toolbar = element("div", "map-toolbar");
    toolbar.append(element("h2", "map-title", "Category map"));
    const centerButton = element("button", "center-map", "Center map");
    centerButton.type = "button";
    toolbar.append(centerButton);
    const viewport = element("div", "map-viewport");
    viewport.setAttribute("aria-label", "Category map. Scroll or drag to explore.");
    const svg = svgElement("svg", {
      class: "semantic-map category-map",
      viewBox: `${-layout.width / 2} ${-layout.height / 2} ${layout.width} ${layout.height}`,
      role: "group",
      "aria-label": `${data.category.name} category map, showing ${layout.nodes.length} of ${data.total} words, including subcategories`,
    });
    layout.rings.forEach((radius) => svg.append(svgElement("circle", {
      class: "category-ring", cx: 0, cy: 0, r: radius, "aria-hidden": "true",
    })));
    const path = svgElement("line", { class: "category-membership-path", x1: 0, y1: 0, x2: 0, y2: 0, "aria-hidden": "true" });
    svg.append(path);
    const focus = svgElement("g", { class: "map-node focal-node category-focus" });
    focus.append(
      svgElement("rect", { x: -layout.focusWidth / 2, y: -layout.focusHeight / 2, width: layout.focusWidth, height: layout.focusHeight, rx: 9 }),
      svgElement("text", { class: "category-focus-label", y: -12, "text-anchor": "middle" }, "CATEGORY"),
      svgElement("text", { class: "category-focus-name", y: 13, "text-anchor": "middle" }, data.category.name),
    );
    svg.append(focus);
    const detail = element("div", "semantic-delta category-detail");
    detail.setAttribute("aria-live", "polite");
    detail.hidden = true;
    const clear = () => {
      svg.classList.remove("has-category-selection");
      svg.querySelectorAll(".is-node-active").forEach((node) => node.classList.remove("is-node-active"));
      detail.hidden = true;
    };
    layout.nodes.forEach((node) => {
      const link = svgElement("a", {
        class: "map-node-link category-word", href: wordUrl(node.word, node.senseId),
        tabindex: "0", role: "link", "data-sense-id": node.senseId,
        "aria-label": `${node.word}${node.partOfSpeech ? `, ${node.partOfSpeech}` : ""}: ${node.gloss}`,
      });
      const group = svgElement("g", { class: "map-node neighbor-node", transform: `translate(${node.x} ${node.y})` });
      group.append(
        svgElement("rect", { x: -node.width / 2, y: -layout.nodeHeight / 2, width: node.width, height: layout.nodeHeight, rx: 6 }),
        svgElement("text", { "text-anchor": "middle", dy: "0.35em" }, node.word),
      );
      link.append(group);
      const inspect = () => {
        clear();
        svg.classList.add("has-category-selection");
        link.classList.add("is-node-active");
        path.setAttribute("x2", node.x);
        path.setAttribute("y2", node.y);
        detail.replaceChildren(element("strong", "semantic-delta-title", node.word));
        if (node.partOfSpeech) detail.append(element("span", "part-of-speech", node.partOfSpeech));
        detail.append(element("span", "", node.gloss));
        const explore = element("a", "delta-explore", `Explore ${node.word} →`);
        explore.href = wordUrl(node.word, node.senseId);
        explore.addEventListener("click", followLocalLink);
        detail.append(explore);
        detail.hidden = false;
      };
      link.addEventListener("mouseenter", inspect);
      link.addEventListener("focus", inspect);
      link.addEventListener("blur", (event) => { if (!detail.contains(event.relatedTarget)) clear(); });
      link.addEventListener("click", followLocalLink);
      link.addEventListener("keydown", (event) => {
        if (event.key === " " || event.key === "Enter") {
          event.preventDefault();
          navigate(link.getAttribute("href"));
        }
      });
      svg.append(link);
    });
    shell.addEventListener("mouseleave", () => { if (!shell.contains(document.activeElement)) clear(); });
    svg.addEventListener("keydown", (event) => { if (event.key === "Escape") clear(); });
    viewport.addEventListener("click", (event) => { if (!event.target.closest("a")) clear(); });
    viewport.append(svg);
    const footer = element("div", "map-footer");
    footer.append(
      element("p", "map-hint", "Choose a word to explore its meaning. Drag to look around."),
      element("span", "map-scale", "Broad families first · Includes subcategories"),
    );
    shell.append(toolbar, viewport, footer, detail);
    if (!layout.nodes.length) {
      shell.append(element("p", "map-empty", "No words have been assigned to this category yet."));
    }
    bindMapViewport(shell, viewport, svg, layout, centerButton, () => renderCategoryMap(data));
    return shell;
  };

  const renderCategory = (data) => {
    document.body.className = "word-mode";
    document.title = `${data.category.name} · Category · WordMap`;
    searchInput.placeholder = "Search WordMap…";
    const page = element("article", "word-page category-page");
    page.append(element("h1", "visually-hidden", `${data.category.name} category`));
    const header = element("header", "sense-context");
    header.append(renderBreadcrumb(data.categoryPath, data.category.id));
    const shown = Math.min(100, new Set(data.words.map((word) => word.senseId)).size);
    const count = shown < data.total ? `Showing ${shown} of ${data.total} words`
      : `${shown} ${shown === 1 ? "word" : "words"}`;
    header.append(element("p", "category-count", count));
    page.append(header, renderCategoryMap(data));
    app.replaceChildren(page);
    app.focus({ preventScroll: true });
    window.scrollTo({ top: 0, behavior: "auto" });
  };

  const renderWord = (wordData, senseData) => {
    document.body.className = "word-mode";
    document.title = `${senseData.sense.word} · WordMap`;
    searchInput.placeholder = "Search WordMap…";

    const page = element("article", "word-page");
    const header = element("header", "sense-context");
    header.append(element("h1", "visually-hidden", senseData.sense.word));
    header.append(renderBreadcrumb(senseData.categoryPath, null, senseData.sense.word));
    header.append(renderSenseContext(wordData, senseData.sense.id));
    page.append(header);

    page.append(renderSemanticCompass(senseData));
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
        renderError(`No WordMap entry found for “${word}”.`, "No entry found");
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
      loadCategory(categoryId, request);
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
    searchInput.placeholder = "Search WordMap…";
    const senseId = new URLSearchParams(window.location.search).get("sense");
    loadWord(word, senseId, request);
  };

  const loadCategory = async (id, request) => {
    app.setAttribute("aria-busy", "true");
    navigationStatus.textContent = "Opening category…";
    const currentPage = app.querySelector(".word-page");
    if (currentPage) currentPage.classList.add("is-loading");
    else renderLoading();
    try {
      const data = await api(`/api/category/${encodeURIComponent(id)}`);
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
