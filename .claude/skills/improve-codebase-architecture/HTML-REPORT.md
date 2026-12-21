# HTML Report Format

Write one HTML file in the OS temp directory. Keep all findings and diagram relationships readable offline. Tailwind and Mermaid load from CDNs. Use Mermaid for graphs and inline HTML or SVG for other visuals such as cross-sections.

## Scaffold

```html
<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>Architecture review for {{repo name}} · {{revision}}</title>
    <script defer src="https://cdn.tailwindcss.com"></script>
    <script type="module">
      import mermaid from "https://cdn.jsdelivr.net/npm/mermaid@11/dist/mermaid.esm.min.mjs";
      mermaid.initialize({ startOnLoad: true, theme: "neutral", securityLevel: "loose" });
    </script>
    <style>
      /* Keep the report readable when either CDN is unavailable. */
      /* Tailwind's preflight overrides plain element rules such as `h2 { … }` and sets border-box
         sizing: write element rules under `main` and set the box sizing here, so the report looks
         the same offline. Mermaid marks its own labels `.label`: give yours another class name. */
      main { max-width: 64rem; margin: auto; padding: 1.5rem; overflow-wrap: anywhere; }
      .mermaid:not(:has(svg)) { position: absolute; visibility: hidden; }
      .mermaid:has(svg .node) + .fallback { display: none; }
      .seam { stroke-dasharray: 4 4; }
      .leak { stroke: #dc2626; }
      .deep { background: linear-gradient(135deg, #0f172a, #1e293b); }
    </style>
  </head>
  <body class="bg-stone-50 text-slate-900 font-sans">
    <main class="max-w-5xl mx-auto px-6 py-12 space-y-12">
      <header>...</header>
      <section id="candidates" class="space-y-10">...</section>
      <section id="top-recommendation">...</section>
    </main>
  </body>
</html>
```

## Header

Give the repo name, reviewed revision and date. Include a compact legend for the diagrams used. A solid box is a module, a dashed line a seam, a red arrow leakage and a thick dark box a deep module.

## Candidate card

The diagrams carry the weight. Prose is sparse, plain, and uses the glossary terms (from the `codebase-design` skill) without ceremony.

Each candidate is one `<article>`:

- **Title**: short, names the deepening (e.g. "Collapse the Order intake pipeline").
- **Badge row**: recommendation strength (`Strong` = emerald, `Worth exploring` = amber, `Speculative` = slate), plus a tag for the dependency category (`in-process`, `local-substitutable`, `ports & adapters`, `mock`).
- **Files**: monospaced list, `font-mono text-sm`.
- **Evidence** — name the caller, expected behavior, baseline and observed result. Distinguish source inspection from execution and label the proposed outcome.
- **Before / After diagram**: the centrepiece. Two columns, side by side. See patterns below.
- **Problem**: one sentence. What hurts.
- **Solution**: one sentence. What changes.
- **Wins**: bullets, ≤6 words each. e.g. "Tests hit one interface", "Pricing logic stops leaking", "Delete 4 shallow wrappers".
- **ADR callout** (if applicable): one line in an amber-tinted box.
- **Next step**: the one full sentence that step 2 of the skill asks for.

No paragraphs of explanation. If the diagram needs a paragraph to be understood, redraw the diagram.

## Diagram patterns

Pick the pattern that fits the candidate. Mix them. Don't make every diagram look the same. Variety is part of the point.

### Mermaid graph (the workhorse for dependencies / call flow)

Use a Mermaid `flowchart` or `graph` for dependencies. Use `linkStyle` to colour leakage edges red and `classDef` to make the deep module dark. Sequence diagrams work well for comparing round trips.

```html
<div class="rounded-lg border border-slate-200 bg-white p-4">
  <pre class="mermaid">
    flowchart LR
      A[OrderHandler] --> B[OrderValidator]
      B --> C[OrderRepo]
      C -.leak.-> D[PricingClient]
      linkStyle 2 stroke:#dc2626,stroke-width:2px
  </pre>
  <div class="fallback">
    OrderHandler → OrderValidator → OrderRepo<br />
    OrderRepo calls PricingClient across the seam.
  </div>
</div>
```

### Hand-built boxes-and-arrows (when Mermaid's layout fights you)

Modules as `<div>`s with borders and labels. Arrows as inline SVG `<line>` or `<path>` elements positioned absolutely over a relative container. Reach for this when you want the "after" diagram to feel like one thick-bordered deep module with greyed-out internals, since Mermaid won't render that with the right weight.

### Cross-section (good for layered shallowness)

Stack horizontal bands (`h-12 border-l-4`) to show layers a call passes through. Before: 6 thin layers each doing nothing. After: 1 thick band labelled with the consolidated responsibility.

### Mass diagram (good for "interface as wide as implementation")

Two rectangles per module: one for interface surface area, one for implementation. Before: interface rectangle is nearly as tall as the implementation rectangle (shallow). After: interface rectangle is short, implementation rectangle is tall (deep).

### Call-graph collapse

Before: a tree of function calls rendered as nested boxes. After: the same tree collapsed into one box, with the now-internal calls shown faded inside it.

## Style guidance

- Lean editorial, not corporate-dashboard. Generous whitespace. Serif optional for headings (`font-serif` works well with stone/slate).
- Colour sparingly: one accent (emerald or indigo) plus red for leakage and amber for warnings.
- Keep diagrams ~320px tall so before/after sits comfortably side by side without scrolling.
- Use `text-xs uppercase tracking-wider` for module labels inside diagrams, so they read as schematic, not as UI.
- The only scripts are the Tailwind CDN and the Mermaid ESM import. The report is otherwise static: no app code, no interactivity beyond Mermaid's own rendering.

## Top recommendation section

Link the recommended candidate to its card and give one sentence on why. When no refactor is warranted, summarize what already works and keep any defects or missing checks in their own section.

## Delivery checks

1. Give each Mermaid diagram an adjacent HTML or inline SVG fallback showing the same relationships. The scaffold hides it once a flowchart renders. Adapt the selector for other diagram types. Open the saved file in a browser with and without network access. Check that the labels, both sides of each comparison and the recommendation remain readable without raw diagram source.
2. Open the report for the owner with `xdg-open` on Linux, `open` on macOS or `start ""` on Windows. Verify the report title or content in the resulting window. A successful launcher exit or a headless render alone cannot establish that the owner’s browser displayed it.
3. On Ubuntu, Snap Chromium can deny reads under a hidden temp directory even when `test -r` succeeds. If the file cannot open there, try an installed browser that can read the same file, such as `google-chrome`, and verify again. Keep the report in place.
4. Give the absolute path and a shell-quoted command to reopen that file with the working launcher, such as `xdg-open '/tmp/architecture-review-20261220-162126.html'`. Use the actual path and launcher. State explicitly if you could verify only the render or launch.

## Tone

Plain English, concise, but the architectural nouns and verbs come straight from the `codebase-design` skill. Concision is not an excuse to drift.

**Use exactly:** module, interface, implementation, depth, deep, shallow, seam, adapter, leverage, locality.

**Never substitute:** component, service, unit (for module) · API, signature (for interface) · boundary (for seam) · layer, wrapper (for module, when you mean module).

**Phrasings that fit the style:**

- "Order intake module is shallow: interface nearly matches the implementation."
- "Pricing leaks across the seam."
- "Deepen: one interface, one place to test."
- "Two adapters justify the seam: HTTP in prod, in-memory in tests."

**Wins bullets** name the gain in glossary terms: *"locality: bugs concentrate in one module"*, *"leverage: one interface, N call sites"*, *"interface shrinks; implementation absorbs the wrappers"*. Don't write *"easier to maintain"* or *"cleaner code"*, because those terms aren't in the glossary and don't earn their place.

No hedging, no throat-clearing, no "it's worth noting that…". If a sentence could be a bullet, make it a bullet. If a bullet could be cut, cut it. If a term isn't in the `codebase-design` glossary, reach for one that is before inventing a new one.
