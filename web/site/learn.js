/* The TransCompilator Learning & Reference Hub.
   Zero dependencies. The same WebAssembly worker and ABI as the Playground. */
(function () {
  "use strict";

  var MAX_STEPS = 2000000;
  var WALL_LIMIT_MS = 5000;
  var HIGHLIGHT_DELAY_MS = 180;
  var STORAGE_KEY = "tc_learn_progress_v1";
  var STORAGE_VERSION = 5;
  var HANDOFF_KEY = "tc_playground_handoff";

  var DIAGNOSTIC_HELP = {
    "TC-E101": {
      why: "A quoted string was not closed before the end of the sentence.",
      fix: "Add the missing closing quote."
    },
    "TC-E102": {
      why: "The source nested blocks deeper than the front end allows.",
      fix: "Split the nested prose into smaller paragraphs."
    },
    "TC-E103": {
      why: "The declaration or block header is not well formed.",
      fix: "Rewrite the declaration using the documented Version 2 prose form."
    },
    "TC-E201": {
      why: "The verb or phrase is not in the computational lexicon.",
      fix: "Use the suggested spelling or a supported Core-7 prose form."
    },
    "TC-E202": {
      why: "An anaphor such as it, its, or the result has no visible antecedent.",
      fix: "Name the value explicitly or introduce it before the anaphor."
    },
    "TC-E203": {
      why: "A reserved control word was used as a user identifier.",
      fix: "Rename the identifier to a non-control word."
    },
    "TC-E204": {
      why: "A loop header has no body in its paragraph or indented block.",
      fix: "Place the loop statements directly below the header."
    },
    "TC-E205": {
      why: "The directive has a recognized verb but no Core-7 lowering.",
      fix: "Rephrase it as assignment, transfer, arithmetic, or a declared phrase."
    },
    "TC-E301": {
      why: "A variable or name was not found in scope.",
      fix: "Declare the name first or use the suggested spelling."
    },
    "TC-E302": {
      why: "A record field was not found on the value.",
      fix: "Use one of the available field names."
    },
    "TC-E303": {
      why: "A function or overload with these arguments was not found.",
      fix: "Check the function name, arity, and argument types."
    },
    "TC-E304": {
      why: "The expression or assignment has incompatible types.",
      fix: "Use a value with the expected type."
    },
    "TC-E401": {
      why: "The lowered module failed Core-7 verification.",
      fix: "Report the paragraph and generated IR; this is a compiler invariant."
    },
    "TC-E402": {
      why: "Execution trapped, exceeded the step budget, or failed an assertion.",
      fix: "Read the runtime message and check loop progress or the failing condition."
    }
  };

  var dom = {};
  var state = {
    data: null,
    chapters: [],
    byId: {},
    currentId: null,
    progress: {},
    referenceQuery: "",
    cards: [],
    exercises: [],
    wasmError: "",
    backdropTimer: null
  };
  var runner = null;

  function el(tag, className) {
    var node = document.createElement(tag);
    if (className) {
      node.className = className;
    }
    return node;
  }

  function text(value) {
    return document.createTextNode(value);
  }

  function appendInline(parent, value) {
    var source = String(value || "");
    var pattern = /(\[[^\]]+\]\([^)]+\)|`[^`]+`|\*\*[^*]+\*\*)/g;
    var cursor = 0;
    var match;
    while ((match = pattern.exec(source)) !== null) {
      if (match.index > cursor) {
        parent.appendChild(text(source.slice(cursor, match.index)));
      }
      var token = match[0];
      if (token.charAt(0) === "`") {
        var code = el("code");
        code.textContent = token.slice(1, -1);
        parent.appendChild(code);
      } else if (token.slice(0, 2) === "**") {
        var strong = el("strong");
        appendInline(strong, token.slice(2, -2));
        parent.appendChild(strong);
      } else {
        var close = token.indexOf("](");
        var link = el("a");
        link.textContent = token.slice(1, close);
        link.href = token.slice(close + 2, -1);
        if (/^https?:/i.test(link.href)) {
          link.target = "_blank";
          link.rel = "noopener";
        }
        parent.appendChild(link);
      }
      cursor = pattern.lastIndex;
    }
    if (cursor < source.length) {
      parent.appendChild(text(source.slice(cursor)));
    }
  }

  function paragraph(textValue, className) {
    var node = el("p", className);
    appendInline(node, textValue);
    return node;
  }

  function readProgress() {
    try {
      var raw = window.localStorage.getItem(STORAGE_KEY);
      if (!raw) {
        return {};
      }
      var parsed = JSON.parse(raw);
      if (
        !parsed ||
        parsed.version !== STORAGE_VERSION ||
        !parsed.chapters ||
        typeof parsed.chapters !== "object"
      ) {
        /* The pre-versioned key could contain a stale all-true map. Treat it
           as legacy data and start from a clean page instead of reporting a
           false 28 / 28. */
        window.localStorage.removeItem(STORAGE_KEY);
        return {};
      }
      var progress = {};
      Object.keys(parsed.chapters).forEach(function (id) {
        if (parsed.chapters[id]) {
          progress[id] = true;
        }
      });
      return progress;
    } catch (error) {
      return {};
    }
  }

  function writeProgress() {
    try {
      var chapters = {};
      Object.keys(state.progress).forEach(function (id) {
        if (state.progress[id]) {
          chapters[id] = new Date().toISOString();
        }
      });
      window.localStorage.setItem(
        STORAGE_KEY,
        JSON.stringify({ version: STORAGE_VERSION, chapters: chapters })
      );
    } catch (error) {
      /* Private mode or a full quota: progress simply stays in memory. */
    }
  }

  function completeChapter(id) {
    if (!id || state.progress[id]) {
      return;
    }
    state.progress[id] = true;
    writeProgress();
    updateProgressUI();
  }

  function resetProgress() {
    state.progress = {};
    try {
      window.localStorage.removeItem(STORAGE_KEY);
    } catch (error) {
      /* The in-memory reset still works when storage is unavailable. */
    }
    updateProgressUI();
  }

  function completedCount() {
    return state.chapters.filter(function (chapter) {
      return state.progress[chapter.id] === true;
    }).length;
  }

  function updateProgressUI() {
    var total = state.chapters.length || 28;
    var done = completedCount();
    if (dom.progressCount) {
      dom.progressCount.textContent = done + " / " + total;
    }
    if (dom.progressBar) {
      dom.progressBar.style.width = (total ? (done / total) * 100 : 0) + "%";
    }
    if (dom.progressReset) {
      dom.progressReset.hidden = done === 0;
    }
    Array.prototype.forEach.call(
      document.querySelectorAll(".chapter-link"),
      function (link) {
        var doneNow = state.progress[link.dataset.chapter] === true;
        var dot = link.querySelector(".chapter-status");
        if (dot) {
          dot.classList.toggle("is-done", doneNow);
        }
        link.dataset.done = doneNow ? "true" : "false";
      }
    );
  }

  function chapterSearchBlob(chapter, part) {
    var bits = [
      String(chapter.number),
      chapter.title,
      chapter.summary,
      (chapter.keywords || []).join(" "),
      part ? "Part " + part.number + " " + part.title : ""
    ];
    (chapter.blocks || []).forEach(function (block) {
      if (block.text) {
        bits.push(block.text);
      }
      if (block.title) {
        bits.push(block.title);
      }
      if (block.caption) {
        bits.push(block.caption);
      }
      if (block.headers) {
        bits.push(block.headers.join(" "));
      }
      if (block.rows) {
        block.rows.forEach(function (row) {
          bits.push(row.join(" "));
        });
      }
      if (block.code) {
        bits.push(block.code);
      }
      if (block.label) {
        bits.push(block.label);
      }
      if (block.detail) {
        bits.push(block.detail);
      }
    });
    if (chapter.exercise) {
      bits.push(chapter.exercise.goal, chapter.exercise.hint, chapter.exercise.solution);
    }
    return bits.join(" ").replace(/[`*]/g, " ").toLowerCase();
  }

  function renderSidebar() {
    dom.nav.textContent = "";
    state.data.parts.forEach(function (part) {
      var group = el("section", "part-group");
      group.dataset.part = part.id;
      var heading = el("h2", "part-title");
      var number = el("span", "part-number");
      number.textContent = part.number;
      heading.appendChild(number);
      heading.appendChild(text(part.title));
      group.appendChild(heading);

      part.chapters.forEach(function (chapter) {
        var link = el("a", "chapter-link");
        link.href = "#" + chapter.id;
        link.dataset.chapter = chapter.id;
        link.dataset.search = chapterSearchBlob(chapter, part);
        var index = el("span", "chapter-index");
        index.textContent = String(chapter.number).padStart(2, "0");
        index.setAttribute("aria-hidden", "true");
        var label = el("span", "chapter-label");
        label.textContent = chapter.title;
        var status = el("span", "chapter-status");
        status.setAttribute("aria-hidden", "true");
        link.appendChild(index);
        link.appendChild(label);
        link.appendChild(status);
        group.appendChild(link);
      });
      dom.nav.appendChild(group);
    });
    updateProgressUI();
  }

  function applyFilter() {
    var query = dom.filter.value.trim().toLowerCase();
    var anyVisible = false;
    Array.prototype.forEach.call(
      dom.nav.querySelectorAll(".part-group"),
      function (group) {
        var anyInGroup = false;
        Array.prototype.forEach.call(
          group.querySelectorAll(".chapter-link"),
          function (link) {
            var visible = !query || link.dataset.search.indexOf(query) >= 0;
            link.hidden = !visible;
            if (visible) {
              anyInGroup = true;
              anyVisible = true;
            }
          }
        );
        group.hidden = !anyInGroup;
      }
    );
    dom.filterEmpty.hidden = anyVisible;
  }

  function chapterIdFromLocation() {
    var hash = window.location.hash.replace(/^#/, "");
    if (hash) {
      try {
        return decodeURIComponent(hash);
      } catch (error) {
        return hash;
      }
    }
    try {
      return new URLSearchParams(window.location.search).get("chapter") || "";
    } catch (error) {
      return "";
    }
  }

  function renderFromLocation() {
    var wanted = chapterIdFromLocation();
    var chapter = state.byId[wanted] || state.chapters[0];
    if (!chapter) {
      return;
    }
    if (wanted !== chapter.id) {
      window.history.replaceState(null, "", "#" + chapter.id);
    } else if (!window.location.hash) {
      window.history.replaceState(null, "", "#" + chapter.id);
    }
    state.currentId = chapter.id;
    renderChapter(chapter);
    closeDrawer();
  }

  function chapterNeighbours(chapter) {
    var index = state.chapters.findIndex(function (candidate) {
      return candidate.id === chapter.id;
    });
    return {
      previous: index > 0 ? state.chapters[index - 1] : null,
      next: index >= 0 && index < state.chapters.length - 1
        ? state.chapters[index + 1]
        : null
    };
  }

  function topChapterNav(chapter) {
    var neighbours = chapterNeighbours(chapter);
    var nav = el("nav", "chapter-topnav");
    nav.setAttribute("aria-label", "Chapter navigation");
    if (neighbours.previous) {
      var previous = el("a");
      previous.href = "#" + neighbours.previous.id;
      previous.textContent = "← Prev";
      previous.setAttribute(
        "aria-label",
        "Previous chapter: " + neighbours.previous.title
      );
      nav.appendChild(previous);
    }
    if (neighbours.previous && neighbours.next) {
      var separator = el("span", "chapter-topnav-sep");
      separator.textContent = "·";
      separator.setAttribute("aria-hidden", "true");
      nav.appendChild(separator);
    }
    if (neighbours.next) {
      var next = el("a");
      next.href = "#" + neighbours.next.id;
      next.textContent = "Next →";
      next.setAttribute(
        "aria-label",
        "Next chapter: " + neighbours.next.title
      );
      nav.appendChild(next);
    }
    return nav;
  }

  function pagerFor(chapter) {
    var neighbours = chapterNeighbours(chapter);
    var nav = el("nav", "chapter-pager bottom");
    nav.setAttribute("aria-label", "Continue reading");
    nav.appendChild(pagerLink(neighbours.previous, "Previous", "previous"));
    nav.appendChild(pagerLink(neighbours.next, "Next", "next"));
    return nav;
  }

  function pagerLink(chapter, label, className) {
    if (!chapter) {
      var placeholder = el("span", "pager-link is-empty " + className);
      placeholder.setAttribute("aria-hidden", "true");
      return placeholder;
    }
    var link = el("a", "pager-link " + className);
    link.href = "#" + chapter.id;
    var kicker = el("span", "pager-kicker");
    kicker.textContent = label;
    var title = el("span", "pager-title");
    title.textContent = chapter.title;
    link.appendChild(kicker);
    link.appendChild(title);
    return link;
  }

  function renderChapter(chapter) {
    var part = chapter.part;
    state.cards = [];
    state.exercises = [];
    var article = el("article", "chapter-view");
    article.dataset.chapter = chapter.id;

    if (state.wasmError) {
      var alert = el("div", "learn-alert");
      alert.id = "learn-wasm-alert";
      alert.textContent = state.wasmError;
      article.appendChild(alert);
    }

    var breadcrumbRow = el("div", "breadcrumb-row");
    var breadcrumb = el("div", "breadcrumb");
    breadcrumb.appendChild(text("Part " + part.number + " · " + part.title));
    breadcrumb.appendChild(el("span", "breadcrumb-sep")).textContent = "·";
    breadcrumb.appendChild(text("Chapter " + chapter.number));
    breadcrumbRow.appendChild(breadcrumb);
    breadcrumbRow.appendChild(topChapterNav(chapter));
    article.appendChild(breadcrumbRow);

    var titleRow = el("div", "chapter-title-row");
    var number = el("span", "chapter-number");
    number.textContent = String(chapter.number).padStart(2, "0");
    var heading = el("h1", "chapter-title");
    heading.textContent = chapter.title;
    titleRow.appendChild(number);
    titleRow.appendChild(heading);
    article.appendChild(titleRow);

    article.appendChild(paragraph(chapter.intro, "chapter-intro"));

    var blocks = chapter.blocks.slice();
    while (blocks.length && blocks[0].type === "epigraph") {
      article.appendChild(renderBlock(blocks.shift(), chapter));
    }

    blocks.forEach(function (block) {
      var rendered = renderBlock(block, chapter);
      if (rendered) {
        article.appendChild(rendered);
      }
    });

    if (chapter.exercise) {
      article.appendChild(renderExercise(chapter.exercise, chapter));
    }

    article.appendChild(pagerFor(chapter));
    dom.content.textContent = "";
    dom.content.appendChild(article);
    applyReferenceFilter();
    resizeEditors();

    document.title = chapter.title + " — The TransCompilator Learn";
    var description = document.querySelector('meta[name="description"]');
    if (description) {
      description.setAttribute(
        "content",
        chapter.summary + " Part of the twenty-eight-chapter TransCompilator language tutorial and reference."
      );
    }

    var activeLink = null;
    Array.prototype.forEach.call(
      dom.nav.querySelectorAll(".chapter-link"),
      function (link) {
        if (link.dataset.chapter === chapter.id) {
          link.setAttribute("aria-current", "page");
          activeLink = link;
        } else {
          link.removeAttribute("aria-current");
        }
      }
    );
    if (activeLink) {
      var sidebarRect = dom.sidebar.getBoundingClientRect();
      var activeRect = activeLink.getBoundingClientRect();
      if (activeRect.top < sidebarRect.top + 20 || activeRect.bottom > sidebarRect.bottom - 20) {
        dom.sidebar.scrollTop += activeRect.top - sidebarRect.top - 80;
      }
    }

    window.scrollTo({ top: 0, behavior: "auto" });
    state.cards.forEach(function (card) {
      scheduleHighlight(card, true);
    });
    state.exercises.forEach(function (card) {
      scheduleHighlight(card, true);
    });
  }

  function renderBlock(block, chapter) {
    switch (block.type) {
      case "epigraph":
        return paragraph(block.text, "chapter-epigraph");
      case "prose":
        return renderProse(block);
      case "note":
        return renderNote(block);
      case "table":
        return renderTable(block, chapter);
      case "table-filter":
        return renderTableFilter(block);
      case "example":
        return renderTryCard(block, chapter);
      case "pipeline":
        return renderPipeline(block);
      case "cli":
        return renderCli(block);
      case "list":
        var list = el(block.ordered ? "ol" : "ul", "prose-list");
        (block.items || []).forEach(function (item) {
          var li = document.createElement("li");
          appendInline(li, item);
          list.appendChild(li);
        });
        return list;
      default:
        if (block.text) {
          return renderProse({ text: block.text });
        }
        return null;
    }
  }

  function renderProse(block) {
    var wrapper = el("div", "prose");
    String(block.text || "").split("\n\n").forEach(function (chunk) {
      if (chunk.trim()) {
        wrapper.appendChild(paragraph(chunk.trim()));
      }
    });
    return wrapper;
  }

  function renderNote(block) {
    var aside = el("aside", "callout " + (block.variant || "truth"));
    var heading = el("h3", "callout-title");
    heading.textContent = block.title || "Note";
    aside.appendChild(heading);
    String(block.text || "").split("\n\n").forEach(function (chunk) {
      if (chunk.trim()) {
        aside.appendChild(paragraph(chunk.trim()));
      }
    });
    return aside;
  }

  function renderTable(block, chapter) {
    var figure = el("figure", "table-block");
    if (block.caption) {
      var caption = el("figcaption", "table-caption");
      caption.textContent = block.caption;
      figure.appendChild(caption);
    }
    var scroll = el("div", "table-scroll");
    var table = el("table");
    if (block.filterable) {
      table.className = "reference-table";
      table.dataset.chapter = chapter.id;
    }
    var thead = document.createElement("thead");
    var headRow = document.createElement("tr");
    (block.headers || []).forEach(function (header) {
      var th = document.createElement("th");
      th.scope = "col";
      th.textContent = header;
      headRow.appendChild(th);
    });
    thead.appendChild(headRow);
    table.appendChild(thead);
    var tbody = document.createElement("tbody");
    (block.rows || []).forEach(function (row) {
      var tr = document.createElement("tr");
      row.forEach(function (cell) {
        var td = document.createElement("td");
        appendInline(td, cell);
        tr.appendChild(td);
      });
      tbody.appendChild(tr);
    });
    table.appendChild(tbody);
    scroll.appendChild(table);
    figure.appendChild(scroll);
    return figure;
  }

  function renderTableFilter(block) {
    var label = el("label", "reference-filter");
    var hidden = el("span", "visually-hidden");
    hidden.textContent = "Filter reference phrases";
    var input = document.createElement("input");
    input.type = "search";
    input.placeholder = block.placeholder || "Filter phrases...";
    input.autocomplete = "off";
    input.spellcheck = false;
    input.value = state.referenceQuery;
    input.addEventListener("input", function () {
      state.referenceQuery = input.value;
      applyReferenceFilter();
    });
    label.appendChild(hidden);
    label.appendChild(input);
    return label;
  }

  function applyReferenceFilter() {
    var query = state.referenceQuery.trim().toLowerCase();
    Array.prototype.forEach.call(
      document.querySelectorAll(".reference-table"),
      function (table) {
        var visible = 0;
        Array.prototype.forEach.call(
          table.querySelectorAll("tbody tr"),
          function (row) {
            var show = !query || row.textContent.toLowerCase().indexOf(query) >= 0;
            row.hidden = !show;
            if (show) {
              visible += 1;
            }
          }
        );
        table.dataset.visibleRows = String(visible);
        var block = table.closest(".table-block");
        if (block) {
          block.classList.toggle("is-filtered-empty", query.length > 0 && visible === 0);
        }
      }
    );
  }

  function renderPipeline(block) {
    var wrapper = el("div", "pipeline-block");
    if (block.title) {
      var caption = el("p", "table-caption");
      caption.textContent = block.title;
      wrapper.appendChild(caption);
    }
    var ol = el("ol", "pipeline");
    (block.steps || []).forEach(function (step) {
      var li = document.createElement("li");
      var label = el("span", "pipeline-label");
      label.textContent = step.label;
      var detail = el("span", "pipeline-detail");
      appendInline(detail, step.detail);
      li.appendChild(label);
      li.appendChild(detail);
      ol.appendChild(li);
    });
    wrapper.appendChild(ol);
    return wrapper;
  }

  function renderCli(block) {
    return renderTable(
      {
        type: "table",
        caption: block.title,
        headers: ["Command", "Purpose"],
        rows: block.rows || []
      },
      { id: "cli" }
    );
  }

  function editorSource(code) {
    return String(code || "").replace(/\n$/, "");
  }

  function sizeEditor(editor) {
    var wrapper = editor.parentNode;
    var width = wrapper.clientWidth || 620;
    var charactersPerLine = Math.max(32, Math.floor((width - 40) / 8.2));
    var visualLines = 0;
    editorSource(editor.value).split("\n").forEach(function (line) {
      visualLines += Math.max(1, Math.ceil(line.length / charactersPerLine));
    });
    var height = Math.min(480, Math.max(86, Math.max(2, visualLines) * 27 + 34));
    wrapper.style.height = height + "px";
  }

  function resizeEditors() {
    state.cards.concat(state.exercises).forEach(function (cardState) {
      sizeEditor(cardState.editor);
    });
  }

  function editorParts(code, label) {
    var wrapper = el("div", "learn-editor");
    var highlight = el("pre", "learn-highlight");
    highlight.setAttribute("aria-hidden", "true");
    var editor = document.createElement("textarea");
    editor.className = "learn-input";
    editor.value = editorSource(code);
    editor.spellcheck = false;
    editor.autocapitalize = "off";
    editor.autocomplete = "off";
    editor.wrap = "soft";
    editor.setAttribute("aria-label", label);
    wrapper.appendChild(highlight);
    wrapper.appendChild(editor);
    sizeEditor(editor);
    return { wrapper: wrapper, highlight: highlight, editor: editor };
  }

  function outputParts() {
    var tray = el("div", "try-output");
    tray.hidden = true;
    var head = el("div", "output-head");
    var heading = el("span", "output-label");
    heading.textContent = "Output";
    var status = el("span", "output-status");
    status.setAttribute("aria-live", "polite");
    status.textContent = "IDLE";
    head.appendChild(heading);
    head.appendChild(status);
    tray.appendChild(head);

    var body = el("div", "output-body");
    var outputPanel = el("div", "output-panel");
    outputPanel.dataset.panel = "output";
    var stdout = el("pre");
    var empty = el("p", "output-empty");
    var diagnostics = el("div", "output-diagnostics");
    outputPanel.appendChild(stdout);
    outputPanel.appendChild(empty);
    outputPanel.appendChild(diagnostics);
    body.appendChild(outputPanel);

    var paraphrasePanel = el("div", "output-panel");
    paraphrasePanel.dataset.panel = "paraphrase";
    paraphrasePanel.hidden = true;
    var paraphrase = el("pre");
    paraphrasePanel.appendChild(paraphrase);
    body.appendChild(paraphrasePanel);

    var irPanel = el("div", "output-panel");
    irPanel.dataset.panel = "ir";
    irPanel.hidden = true;
    var ir = el("pre");
    irPanel.appendChild(ir);
    body.appendChild(irPanel);

    tray.appendChild(body);
    return {
      tray: tray,
      status: status,
      stdout: stdout,
      empty: empty,
      diagnostics: diagnostics,
      paraphrase: paraphrase,
      ir: ir,
      panels: {
        output: outputPanel,
        paraphrase: paraphrasePanel,
        ir: irPanel
      }
    };
  }

  function setOutputView(cardState, view) {
    var next = view === "paraphrase" || view === "ir" ? view : "output";
    cardState.view = next;
    cardState.output.panels.output.hidden = next !== "output";
    cardState.output.panels.paraphrase.hidden = next !== "paraphrase";
    cardState.output.panels.ir.hidden = next !== "ir";
    if (cardState.paraphraseButton) {
      cardState.paraphraseButton.setAttribute(
        "aria-pressed",
        next === "paraphrase" ? "true" : "false"
      );
    }
    if (cardState.irButton) {
      cardState.irButton.setAttribute("aria-pressed", next === "ir" ? "true" : "false");
    }
  }

  function renderTryCard(block, chapter) {
    var card = el("article", "try-card");
    card.dataset.exampleId = block.id;
    var head = el("div", "try-head");
    var heading = el("div", "try-heading");
    var kicker = el("span", "try-kicker");
    kicker.textContent = "Try it Yourself";
    var title = el("h3", "try-title");
    title.textContent = block.title || "Live example";
    heading.appendChild(kicker);
    heading.appendChild(title);
    var actions = el("div", "try-actions");
    var runButton = el("button", "learn-button primary");
    runButton.type = "button";
    runButton.textContent = "Run";
    var resetButton = el("button", "learn-button");
    resetButton.type = "button";
    resetButton.textContent = "Reset";
    var openButton = el("button", "learn-button");
    openButton.type = "button";
    openButton.textContent = "Open in Playground";
    actions.appendChild(runButton);
    actions.appendChild(resetButton);
    actions.appendChild(openButton);
    head.appendChild(heading);
    head.appendChild(actions);
    card.appendChild(head);

    if (block.caption) {
      var caption = el("p", "try-caption");
      appendInline(caption, block.caption);
      card.appendChild(caption);
    }

    var parts = editorParts(block.code, (block.title || "Example") + " natural-English source");
    card.appendChild(parts.wrapper);

    var foot = el("div", "try-foot");
    var hint = el("span", "try-hint");
    hint.textContent = "Press Run or Ctrl+Enter";
    var toggles = el("div", "try-toggles");
    var paraphraseButton = el("button", "toggle-button");
    paraphraseButton.type = "button";
    paraphraseButton.textContent = "Paraphrase";
    paraphraseButton.disabled = true;
    paraphraseButton.setAttribute("aria-pressed", "false");
    var irButton = el("button", "toggle-button");
    irButton.type = "button";
    irButton.textContent = "Core-7 IR";
    irButton.disabled = true;
    irButton.setAttribute("aria-pressed", "false");
    toggles.appendChild(paraphraseButton);
    toggles.appendChild(irButton);
    foot.appendChild(hint);
    foot.appendChild(toggles);
    card.appendChild(foot);

    var output = outputParts();
    card.appendChild(output.tray);

    var cardState = {
      kind: "example",
      chapterId: chapter.id,
      block: block,
      root: card,
      editor: parts.editor,
      highlight: parts.highlight,
      output: output,
      runButton: runButton,
      resetButton: resetButton,
      openButton: openButton,
      paraphraseButton: paraphraseButton,
      irButton: irButton,
      view: "output",
      hasResult: false,
      busy: false,
      highlightTimer: null,
      highlightSequence: 0
    };
    state.cards.push(cardState);

    runButton.addEventListener("click", function () {
      runExample(cardState);
    });
    resetButton.addEventListener("click", function () {
      cardState.editor.value = editorSource(block.code);
      sizeEditor(cardState.editor);
      output.tray.hidden = true;
      output.status.className = "output-status";
      output.status.textContent = "IDLE";
      cardState.hasResult = false;
      cardState.paraphraseButton.disabled = true;
      cardState.irButton.disabled = true;
      setOutputView(cardState, "output");
      cardState.editor.focus();
      scheduleHighlight(cardState, true);
    });
    openButton.addEventListener("click", function () {
      openInPlayground(cardState.editor.value);
    });
    paraphraseButton.addEventListener("click", function () {
      setOutputView(
        cardState,
        cardState.view === "paraphrase" ? "output" : "paraphrase"
      );
    });
    irButton.addEventListener("click", function () {
      setOutputView(cardState, cardState.view === "ir" ? "output" : "ir");
    });
    bindEditorEvents(cardState, function () {
      runExample(cardState);
    });
    return card;
  }

  function bindEditorEvents(cardState, onRun) {
    cardState.editor.addEventListener("input", function () {
      sizeEditor(cardState.editor);
      scheduleHighlight(cardState, false);
    });
    cardState.editor.addEventListener("scroll", function () {
      syncEditorScroll(cardState);
    });
    cardState.editor.addEventListener("keydown", function (event) {
      if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
        event.preventDefault();
        onRun();
        return;
      }
      if (event.key === "Tab" && !event.shiftKey) {
        event.preventDefault();
        var start = cardState.editor.selectionStart;
        var end = cardState.editor.selectionEnd;
        cardState.editor.setRangeText("  ", start, end, "end");
        sizeEditor(cardState.editor);
        scheduleHighlight(cardState, false);
      }
    });
  }

  function syncEditorScroll(cardState) {
    cardState.highlight.scrollTop = cardState.editor.scrollTop;
    cardState.highlight.scrollLeft = cardState.editor.scrollLeft;
  }

  function scheduleHighlight(cardState, immediate) {
    if (cardState.highlightTimer !== null) {
      window.clearTimeout(cardState.highlightTimer);
      cardState.highlightTimer = null;
    }
    cardState.highlightTimer = window.setTimeout(function () {
      cardState.highlightTimer = null;
      requestHighlight(cardState);
    }, immediate ? 0 : HIGHLIGHT_DELAY_MS);
  }

  function requestHighlight(cardState) {
    if (!runner) {
      return;
    }
    var code = cardState.editor.value;
    cardState.highlightSequence += 1;
    var sequence = cardState.highlightSequence;
    runner.highlight(code, function (tokens) {
      if (sequence !== cardState.highlightSequence) {
        return;
      }
      if (cardState.editor.value !== code) {
        return;
      }
      renderHighlight(cardState, tokens);
    });
  }

  function appendHighlightToken(parent, value, kind) {
    if (!value) {
      return;
    }
    var span = el("span", "token-" + kind);
    span.textContent = value;
    parent.appendChild(span);
  }

  function renderHighlight(cardState, tokens) {
    var lines = cardState.editor.value.split("\n");
    var byLine = {};
    (tokens || []).forEach(function (token) {
      if (!byLine[token.line]) {
        byLine[token.line] = [];
      }
      byLine[token.line].push(token);
    });
    var fragment = document.createDocumentFragment();
    lines.forEach(function (line, index) {
      var row = el("div", "highlight-line");
      var lineTokens = (byLine[index] || []).slice().sort(function (left, right) {
        return left.start - right.start || right.len - left.len;
      });
      var cursor = 0;
      lineTokens.forEach(function (token) {
        if (token.start < cursor || token.start >= line.length || token.len <= 0) {
          return;
        }
        var end = Math.min(line.length, token.start + token.len);
        if (end <= token.start) {
          return;
        }
        if (token.start > cursor) {
          row.appendChild(text(line.slice(cursor, token.start)));
        }
        appendHighlightToken(row, line.slice(token.start, end), token.kind);
        cursor = end;
      });
      if (cursor < line.length) {
        row.appendChild(text(line.slice(cursor)));
      }
      if (!row.textContent) {
        row.textContent = "\u200b";
      }
      fragment.appendChild(row);
    });
    cardState.highlight.textContent = "";
    cardState.highlight.appendChild(fragment);
    syncEditorScroll(cardState);
  }

  function renderDiagnosticCards(container, diagnostics, payload) {
    container.textContent = "";
    var items = diagnostics.slice();
    if (!items.length && payload && payload.exit_code !== 0 && payload.exit_code !== undefined) {
      items.push({
        line: 1,
        col: 1,
        severity: "error",
        category: "RUNTIME",
        code: "",
        message: (payload.stderr || "The program exited with a nonzero status.").trim()
      });
    }
    if (!items.length) {
      return;
    }
    items.forEach(function (diagnostic) {
      var card = el("div", "diag-card");
      var head = el("div", "diag-head");
      var code = el("span", "diag-code");
      code.textContent = diagnostic.code || diagnostic.category || "ERROR";
      var location = el("span", "diag-loc");
      location.textContent = "line " + (diagnostic.line || 1) + ":" + (diagnostic.col || 1);
      head.appendChild(code);
      head.appendChild(location);
      card.appendChild(head);
      var message = el("p", "diag-message");
      message.textContent = diagnostic.message || "The program could not be evaluated.";
      card.appendChild(message);
      var help = DIAGNOSTIC_HELP[diagnostic.code] || {
        why: diagnostic.category === "WORKER"
          ? "The WebAssembly worker could not evaluate this passage."
          : "The compiler rejected this passage at the reported location.",
        fix: diagnostic.category === "WORKER"
          ? "Build the site with make web and run the preview from a local server."
          : "Rewrite the sentence using the supported prose form shown in the reference."
      };
      var grid = el("dl", "diag-grid");
      [["Where", "program.eng:" + (diagnostic.line || 1) + ":" + (diagnostic.col || 1)],
        ["Why", help.why],
        ["Fix", help.fix]].forEach(function (entry) {
        var dt = document.createElement("dt");
        dt.textContent = entry[0];
        var dd = document.createElement("dd");
        dd.textContent = entry[1];
        grid.appendChild(dt);
        grid.appendChild(dd);
      });
      card.appendChild(grid);
      container.appendChild(card);
    });
  }

  function applyRunResult(cardState, payload, elapsed, runCode) {
    var output = cardState.output;
    var diagnostics = Array.isArray(payload.diagnostics) ? payload.diagnostics : [];
    var errors = diagnostics.filter(function (diagnostic) {
      return diagnostic.severity !== "warning";
    });
    var failed = !payload.ok || payload.exit_code !== 0 || errors.length > 0;
    var timedOut = errors.some(function (diagnostic) {
      return diagnostic.category === "TIMEOUT";
    });
    var firstCode = errors.reduce(function (found, diagnostic) {
      return found || diagnostic.code || "";
    }, "");
    output.tray.hidden = false;
    output.status.className = "output-status " + (failed ? "fail" : "pass");
    output.status.textContent = timedOut
      ? "TIMEOUT"
      : firstCode
        ? firstCode
        : failed
          ? (payload.exit_code !== 0 && payload.exit_code !== undefined ? "EXIT " + payload.exit_code : "FAIL")
          : "PASS";
    cardState.hasResult = true;
    if (cardState.paraphraseButton) {
      cardState.paraphraseButton.disabled = false;
    }
    if (cardState.irButton) {
      cardState.irButton.disabled = false;
    }
    setOutputView(cardState, "output");

    var stdout = payload.stdout || "";
    var stderr = !diagnostics.length ? (payload.stderr || "") : "";
    if (stdout) {
      output.stdout.textContent = stdout;
      output.stdout.hidden = false;
      output.empty.hidden = true;
    } else if (stderr) {
      output.stdout.textContent = stderr;
      output.stdout.hidden = false;
      output.empty.hidden = true;
    } else {
      output.stdout.textContent = "";
      output.stdout.hidden = true;
      output.empty.hidden = false;
      output.empty.textContent = failed
        ? "No output was returned."
        : "Program finished with no output.";
    }

    renderDiagnosticCards(output.diagnostics, diagnostics, payload);
    var paraphrase = payload.paraphrase || "";
    output.paraphrase.textContent = paraphrase || "No paraphrase was produced for this program.";
    var ir = payload.ir || "";
    output.ir.textContent = ir || "No verified Core-7 IR was produced for this program.";

    if (!failed) {
      completeChapter(cardState.chapterId);
    }
    if (Array.isArray(payload.tokens) && runCode === cardState.editor.value) {
      cardState.highlightSequence += 1;
      var sequence = cardState.highlightSequence;
      var tokens = payload.tokens;
      window.setTimeout(function () {
        if (sequence === cardState.highlightSequence) {
          renderHighlight(cardState, tokens);
        }
      }, 0);
    }
    if (elapsed !== undefined) {
      output.status.setAttribute(
        "aria-label",
        output.status.textContent + ", " + Math.round(elapsed) + " milliseconds"
      );
    }
  }

  function runExample(cardState) {
    if (cardState.busy) {
      return;
    }
    cardState.busy = true;
    cardState.runButton.disabled = true;
    var output = cardState.output;
    output.tray.hidden = false;
    output.status.className = "output-status";
    output.status.textContent = "RUNNING";
    output.stdout.textContent = "";
    output.stdout.hidden = true;
    output.empty.hidden = false;
    output.empty.textContent = "Running…";
    output.diagnostics.textContent = "";
    cardState.paraphraseButton.disabled = true;
    cardState.irButton.disabled = true;
    setOutputView(cardState, "output");
    var code = cardState.editor.value;
    runner.run(code, function (payload, elapsed) {
      cardState.busy = false;
      cardState.runButton.disabled = false;
      applyRunResult(cardState, payload, elapsed, code);
      scheduleHighlight(cardState, true);
    });
  }

  function renderExercise(item, chapter) {
    var card = el("article", "exercise-card");
    card.id = "exercise-" + item.id;
    var head = el("div", "exercise-head");
    var heading = el("div", "exercise-heading");
    var kicker = el("span", "exercise-kicker");
    kicker.textContent = "Try an Exercise";
    var title = el("h3", "exercise-title");
    title.textContent = "Check your passage";
    heading.appendChild(kicker);
    heading.appendChild(title);
    var chapterTag = el("span", "chapter-tag");
    chapterTag.textContent = "Chapter " + chapter.number;
    head.appendChild(heading);
    head.appendChild(chapterTag);
    card.appendChild(head);

    var goal = paragraph(item.goal, "exercise-goal");
    card.appendChild(goal);

    var parts = editorParts(item.starter, "Exercise source for chapter " + chapter.number);
    card.appendChild(parts.wrapper);

    var foot = el("div", "exercise-foot");
    var footHint = el("span", "try-hint");
    footHint.textContent = "Press Check Answer or Ctrl+Enter";
    var actions = el("div", "exercise-actions");
    var checkButton = el("button", "learn-button primary");
    checkButton.type = "button";
    checkButton.textContent = "Check Answer";
    var hintButton = el("button", "learn-button");
    hintButton.type = "button";
    hintButton.textContent = "Show Hint";
    var revealButton = el("button", "learn-button");
    revealButton.type = "button";
    revealButton.textContent = "Reveal Solution";
    var resetButton = el("button", "learn-button");
    resetButton.type = "button";
    resetButton.textContent = "Reset";
    actions.appendChild(checkButton);
    actions.appendChild(hintButton);
    actions.appendChild(revealButton);
    actions.appendChild(resetButton);
    foot.appendChild(footHint);
    foot.appendChild(actions);
    card.appendChild(foot);

    var hint = paragraph(item.hint, "exercise-hint");
    hint.hidden = true;
    card.appendChild(hint);

    var result = el("div", "exercise-result");
    result.hidden = true;
    result.setAttribute("aria-live", "polite");
    card.appendChild(result);

    var cardState = {
      kind: "exercise",
      chapterId: chapter.id,
      item: item,
      root: card,
      editor: parts.editor,
      highlight: parts.highlight,
      result: result,
      checkButton: checkButton,
      hintButton: hintButton,
      revealButton: revealButton,
      resetButton: resetButton,
      busy: false,
      highlightTimer: null,
      highlightSequence: 0
    };
    state.exercises.push(cardState);

    checkButton.addEventListener("click", function () {
      checkExercise(cardState);
    });
    hintButton.addEventListener("click", function () {
      hint.hidden = !hint.hidden;
      hintButton.textContent = hint.hidden ? "Show Hint" : "Hide Hint";
    });
    revealButton.addEventListener("click", function () {
      cardState.editor.value = editorSource(item.solution);
      sizeEditor(cardState.editor);
      result.hidden = true;
      cardState.editor.focus();
      scheduleHighlight(cardState, true);
    });
    resetButton.addEventListener("click", function () {
      cardState.editor.value = editorSource(item.starter);
      sizeEditor(cardState.editor);
      result.hidden = true;
      result.className = "exercise-result";
      cardState.editor.focus();
      scheduleHighlight(cardState, true);
    });
    bindEditorEvents(cardState, function () {
      checkExercise(cardState);
    });
    return card;
  }

  function checkExercise(cardState) {
    if (cardState.busy) {
      return;
    }
    cardState.busy = true;
    cardState.checkButton.disabled = true;
    var code = cardState.editor.value;
    var result = cardState.result;
    result.hidden = false;
    result.className = "exercise-result";
    result.textContent = "";
    var checking = el("p", "exercise-verdict");
    checking.textContent = "Checking…";
    result.appendChild(checking);
    var expected = cardState.item.expectedOutput || "";
    runner.run(code, function (payload, elapsed) {
      cardState.busy = false;
      cardState.checkButton.disabled = false;
      var diagnostics = Array.isArray(payload.diagnostics) ? payload.diagnostics : [];
      var errors = diagnostics.filter(function (diagnostic) {
        return diagnostic.severity !== "warning";
      });
      var failed = !payload.ok || payload.exit_code !== 0 || errors.length > 0;
      var actual = payload.stdout || "";
      var patterns = cardState.item.requiredPatterns || [];
      var missing = patterns.filter(function (pattern) {
        return code.toLowerCase().indexOf(String(pattern).toLowerCase()) < 0;
      });
      var outputMatches = actual === expected;
      var passed = !failed && outputMatches && missing.length === 0;

      result.className = "exercise-result " + (passed ? "is-pass" : "is-fail");
      result.textContent = "";
      var verdict = el("p", "exercise-verdict");
      verdict.textContent = passed ? "Pass · chapter marked complete" : "Not yet";
      result.appendChild(verdict);

      if (passed) {
        completeChapter(cardState.chapterId);
        var success = el("p");
        success.textContent = "Your passage produced the expected output in " +
          Math.round(elapsed) + " ms.";
        result.appendChild(success);
        if (actual) {
          var proof = el("pre");
          proof.textContent = actual;
          result.appendChild(proof);
        }
      } else {
        if (!outputMatches) {
          var expectedLabel = el("p");
          expectedLabel.textContent = "Expected output:";
          result.appendChild(expectedLabel);
          var expectedBlock = el("pre");
          expectedBlock.textContent = expected || "(no output)";
          result.appendChild(expectedBlock);
          var actualLabel = el("p");
          actualLabel.textContent = "Your output:";
          result.appendChild(actualLabel);
          var actualBlock = el("pre");
          actualBlock.textContent = actual || "(no output)";
          result.appendChild(actualBlock);
        }
        if (missing.length) {
          var missingNote = el("p");
          missingNote.textContent = "Use at least one of these phrases in your passage: " +
            missing.map(function (pattern) { return "`" + pattern + "`"; }).join(", ") + ".";
          result.appendChild(missingNote);
        }
        if (diagnostics.length) {
          var diagnosticWrap = el("div");
          renderDiagnosticCards(diagnosticWrap, diagnostics, payload);
          result.appendChild(diagnosticWrap);
        } else if (failed) {
          var runtimeNote = el("p");
          runtimeNote.textContent = (payload.stderr || "The program exited with a nonzero status.").trim();
          result.appendChild(runtimeNote);
        }
      }
      scheduleHighlight(cardState, true);
    });
  }

  function openInPlayground(code) {
    try {
      window.sessionStorage.setItem(HANDOFF_KEY, code);
      window.location.href = "./index.html";
    } catch (error) {
      window.location.href = "./index.html#code=" + encodeURIComponent(code);
    }
  }

  function setDrawer(open) {
    if (state.backdropTimer !== null) {
      window.clearTimeout(state.backdropTimer);
      state.backdropTimer = null;
    }
    dom.sidebar.classList.toggle("is-open", open);
    dom.menu.setAttribute("aria-expanded", open ? "true" : "false");
    dom.menu.setAttribute("aria-label", open ? "Close chapter list" : "Open chapter list");
    if (open) {
      dom.backdrop.hidden = false;
      window.requestAnimationFrame(function () {
        dom.backdrop.classList.add("is-open");
      });
    } else {
      dom.backdrop.classList.remove("is-open");
      state.backdropTimer = window.setTimeout(function () {
        state.backdropTimer = null;
        if (!dom.sidebar.classList.contains("is-open")) {
          dom.backdrop.hidden = true;
        }
      }, 190);
    }
  }

  function closeDrawer() {
    if (dom.sidebar.classList.contains("is-open")) {
      setDrawer(false);
    }
  }

  function bindGlobalEvents() {
    dom.menu.addEventListener("click", function () {
      setDrawer(!dom.sidebar.classList.contains("is-open"));
    });
    dom.backdrop.addEventListener("click", closeDrawer);
    dom.filter.addEventListener("input", applyFilter);
    if (dom.progressReset) {
      dom.progressReset.addEventListener("click", resetProgress);
    }
    dom.nav.addEventListener("click", function (event) {
      if (event.target.closest("a[href^=\"#\"]")) {
        closeDrawer();
      }
    });
    document.addEventListener("keydown", function (event) {
      if (event.key === "Escape") {
        closeDrawer();
      }
    });
    window.addEventListener("hashchange", renderFromLocation);
    var resizeFrame = null;
    window.addEventListener("resize", function () {
      if (window.innerWidth > 900) {
        closeDrawer();
      }
      if (resizeFrame !== null) {
        window.cancelAnimationFrame(resizeFrame);
      }
      resizeFrame = window.requestAnimationFrame(function () {
        resizeFrame = null;
        resizeEditors();
      });
    });
  }

  function showLoadError(message) {
    dom.content.textContent = "";
    var card = el("div", "loading-card");
    var kicker = el("p", "loading-kicker");
    kicker.textContent = "The TransCompilator";
    var title = el("p", "loading-title");
    title.textContent = "The curriculum could not be loaded.";
    var body = el("p", "loading-text");
    body.textContent = message + " Serve the site with `python3 -m http.server -d web/site 8080`, then open /learn.html.";
    card.appendChild(kicker);
    card.appendChild(title);
    card.appendChild(body);
    dom.content.appendChild(card);
  }

  function Runner() {
    var worker = null;
    var ready = false;
    var active = null;
    var queue = [];
    var timeoutId = null;
    var highlightSequence = 0;
    var highlightCallbacks = {};
    var pendingHighlights = [];
    var self = this;
    var fatalMessage = "";
    self.onFatal = null;

    function errorPayload(message) {
      return {
        ok: false,
        version: "",
        stdout: "",
        stderr: "",
        exit_code: 1,
        steps: 0,
        diagnostics: [{
          line: 1,
          col: 1,
          severity: "error",
          category: "WORKER",
          code: "",
          message: message
        }],
        trace: [],
        tokens: [],
        paraphrase: "",
        ir: ""
      };
    }

    function clearTimer() {
      if (timeoutId !== null) {
        window.clearTimeout(timeoutId);
        timeoutId = null;
      }
    }

    function finish(payload, elapsed) {
      clearTimer();
      var job = active;
      active = null;
      if (job) {
        job.callback(payload, elapsed);
      }
      pump();
      flushHighlights();
    }

    function failAll(message) {
      fatalMessage = message;
      ready = false;
      if (self.onFatal) {
        self.onFatal(message);
      }
      if (active) {
        var job = active;
        active = null;
        clearTimer();
        job.callback(errorPayload(message), 0);
      }
      while (queue.length) {
        queue.shift().callback(errorPayload(message), 0);
      }
      pendingHighlights.forEach(function (entry) {
        entry.callback([]);
      });
      pendingHighlights = [];
      highlightCallbacks = {};
    }

    function onMessage(event) {
      var data = event.data || {};
      if (data.type === "ready") {
        ready = true;
        fatalMessage = "";
        pump();
        flushHighlights();
        return;
      }
      if (data.type === "tokens") {
        var callback = highlightCallbacks[data.id];
        if (callback) {
          delete highlightCallbacks[data.id];
          callback(Array.isArray(data.tokens) ? data.tokens : []);
        }
        return;
      }
      if (data.type === "fatal") {
        if (worker) {
          worker.terminate();
          worker = null;
        }
        failAll(data.message || "The WebAssembly module could not be loaded.");
        return;
      }
      if (data.type === "error") {
        if (worker) {
          worker.terminate();
          worker = null;
        }
        clearTimer();
        var message = data.message || "The WebAssembly worker failed.";
        if (active) {
          var failedJob = active;
          active = null;
          failedJob.callback(errorPayload(message), 0);
        }
        spawn();
        return;
      }
      if (data.type === "result") {
        var elapsed = active ? window.performance.now() - active.started : 0;
        finish(data.payload || {}, elapsed);
      }
    }

    function spawn() {
      ready = false;
      try {
        worker = new Worker("./worker.js");
      } catch (error) {
        failAll("The WebAssembly worker could not be created: " + String(error));
        return;
      }
      worker.onmessage = onMessage;
      worker.onerror = function () {
        if (worker) {
          worker.terminate();
          worker = null;
        }
        failAll("The WebAssembly worker stopped unexpectedly. Build the site with `make web` and reload.");
      };
    }

    function onTimeout() {
      timeoutId = null;
      if (!active) {
        return;
      }
      var job = active;
      active = null;
      if (worker) {
        worker.terminate();
        worker = null;
      }
      job.callback({
        ok: false,
        stdout: "",
        stderr: "",
        exit_code: 1,
        diagnostics: [{
          line: 1,
          col: 1,
          severity: "error",
          category: "TIMEOUT",
          code: "",
          message: "Execution stopped: the five-second wall-clock limit was exceeded. The worker was restarted."
        }],
        tokens: [],
        paraphrase: "",
        ir: ""
      }, WALL_LIMIT_MS);
      spawn();
    }

    function pump() {
      if (!ready || active || !queue.length) {
        return;
      }
      active = queue.shift();
      active.started = window.performance.now();
      timeoutId = window.setTimeout(onTimeout, WALL_LIMIT_MS);
      try {
        worker.postMessage({ type: "run", code: active.code, maxSteps: MAX_STEPS });
      } catch (error) {
        var job = active;
        active = null;
        clearTimer();
        job.callback(errorPayload("The run request could not be sent: " + String(error)), 0);
        spawn();
      }
    }

    function flushHighlights() {
      if (!ready || active) {
        return;
      }
      var entries = pendingHighlights;
      pendingHighlights = [];
      entries.forEach(function (entry) {
        sendHighlight(entry.code, entry.callback);
      });
    }

    function sendHighlight(code, callback) {
      if (!ready || !worker) {
        pendingHighlights.push({ code: code, callback: callback });
        return;
      }
      highlightSequence += 1;
      var id = highlightSequence;
      highlightCallbacks[id] = callback;
      try {
        worker.postMessage({ type: "highlight", id: id, code: code });
      } catch (error) {
        delete highlightCallbacks[id];
        callback([]);
      }
    }

    self.start = spawn;
    self.run = function (code, callback) {
      queue.push({ code: code, callback: callback });
      if (fatalMessage) {
        var payload = errorPayload(fatalMessage);
        while (queue.length) {
          queue.shift().callback(payload, 0);
        }
        return;
      }
      pump();
    };
    self.highlight = function (code, callback) {
      if (active || !ready) {
        pendingHighlights.push({ code: code, callback: callback });
        return;
      }
      sendHighlight(code, callback);
    };
    self.isBusy = function () {
      return Boolean(active);
    };
  }

  function registerServiceWorker() {
    if ("serviceWorker" in navigator) {
      window.addEventListener("load", function () {
        navigator.serviceWorker.register("./sw.js").catch(function () {});
      });
    }
  }

  function init() {
    dom.menu = document.getElementById("learn-menu");
    dom.sidebar = document.getElementById("learn-sidebar");
    dom.backdrop = document.getElementById("learn-backdrop");
    dom.filter = document.getElementById("chapter-filter");
    dom.nav = document.getElementById("chapter-nav");
    dom.filterEmpty = document.getElementById("filter-empty");
    dom.content = document.getElementById("learn-content");
    dom.progressCount = document.getElementById("progress-count");
    dom.progressBar = document.getElementById("progress-bar");
    dom.progressReset = document.getElementById("progress-reset");

    state.progress = readProgress();
    bindGlobalEvents();
    registerServiceWorker();

    runner = new Runner();
    runner.onFatal = function (message) {
      state.wasmError = message;
      var article = document.querySelector(".chapter-view");
      if (article && !document.getElementById("learn-wasm-alert")) {
        var alert = el("div", "learn-alert");
        alert.id = "learn-wasm-alert";
        alert.textContent = message;
        article.insertBefore(alert, article.firstChild);
      }
    };
    runner.start();

    fetch("./learn-data.json?v=10", { cache: "no-cache" })
      .then(function (response) {
        if (!response.ok) {
          throw new Error("HTTP " + response.status);
        }
        return response.json();
      })
      .then(function (data) {
        state.data = data;
        data.parts.forEach(function (part) {
          part.chapters.forEach(function (chapter) {
            chapter.part = part;
            state.chapters.push(chapter);
            state.byId[chapter.id] = chapter;
          });
        });
        var knownProgress = {};
        state.chapters.forEach(function (chapter) {
          if (state.progress[chapter.id]) {
            knownProgress[chapter.id] = true;
          }
        });
        state.progress = knownProgress;
        renderSidebar();
        renderFromLocation();
      })
      .catch(function (error) {
        showLoadError("The curriculum JSON could not be read. " + String(error.message || error));
      });
  }

  init();
})();
