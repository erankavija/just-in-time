# Using the Web UI

> **Diátaxis Type:** How-To Guide

`jit-server` serves a read-only web UI over the repository it opens: timelines of
closed work, the open-work graph, the event feed, containers in time, issues,
their documents, and the project's declared items. [Deployment](deployment.md)
covers starting the server; open `http://localhost:3000` once it runs.

Every view and selection has its own URL, so a link to what you see opens the
same view for anyone serving the same repository.

## Views

The tabs across the top lead to four views; the others open from them.

| View | What it shows |
|------|---------------|
| **Timeline** | Completed issues per week over the whole history; drag across the chart to choose a range. Below it, one lane per container with work closed in the range, its closures marked by day; the containers with open work and nothing closed in the range; and the **Now** column, the open issues by state. |
| **Graph** | The open work and its dependencies. Issue cards show whenever they fit on screen at a readable size; otherwise the graph groups them by container, at the level the **Group by** switch shows. When the default groups do not fit, the graph moves to a more strategic level and says so in the switch. A level selected with **Group by** stays fixed. An open container above that level shows as its own card. Open a group to see its members in place. Selecting a card shows its detail beside the graph. |
| **Feed** | The newest events of the event log, grouped by day and filtered by event type, issue, container, gate, or actor; it updates as the repository changes. **Load older** reads further back. |
| **Project** | The declared item kinds and their items, the type hierarchy, and the label namespaces. |
| **Container** | Opened from a timeline lane or a group. **Overview** is the container's own detail; **Time** draws each issue under it as a bar from claim to close (from first ready while unclaimed; ◇ for an open issue never ready), with the dependencies between them; **Artifacts** lists the documents of the container and every issue under it. |
| **Issue** | An issue's description, documents, dependencies and dependents, gates, declared items, times, and labels. |
| **Document** | A document of an issue, or a repository file, rendered by its format: markdown with math, tables, CSV, JSON, TOML, images, and HTML in a sandbox. A fragment in the URL (a heading, a table row, a line range) selects part of it. |
| **Item** | A declared item, where it is declared, the gate it defines if any, and the issues that link to it. |

Each issue state has one style in every view: its colour, and a mark, outline,
or strike-through that tells it apart without colour. Blocked is a ready or
backlog issue with unmet dependencies. The Time tab, the timeline's **Now**
column, the graph, and the feed each show a legend of the states on screen.

Item addresses in descriptions and documents (`@/<kind>/<self-id>`, as in the
[item address reference](../reference/item-addresses.md)) link to their items,
and labels in a kind's link namespaces link to the item they name. An address
that names no existing item shows muted, with a tooltip, rather than as a link.

The search box in the top bar (press `/` to reach it) finds issues, open or
closed, by short ID or title as you type, then by description. Arrow keys and
Enter, or a click, open the issue.

The **⋯** menu holds the light and dark theme choice, which follows the system
until you pick one, and **Refresh**, which reloads what the views show.

## Diagrams

A fenced code block tagged `mermaid` in a description or a markdown document
renders as a [Mermaid](https://mermaid.js.org/) diagram, in Mermaid's light or
dark theme to match the page; a [repository theme](#theming) does not recolour
diagrams. The renderer loads only on a page that shows a diagram. Diagram text displays
as plain text, and click actions in a diagram do nothing. A diagram that does
not parse shows its source under the parse error.

````markdown
```mermaid
flowchart LR
  plan --> build --> ship
```
````

Diagram limitations:

| Left out | What a diagram that uses it shows |
|----------|-----------------------------------|
| Architecture diagrams (`architecture-beta`) | Its source, under a notice that the diagram type is not included |
| ELK layouts (`layout: elk` and the `elk.*` algorithms) | The diagram, laid out with Mermaid's default dagre layout |

## Theming

A repository restyles the UI with one stylesheet that overrides the UI's
tokens. Declare it in `.jit/config.toml`, by its path in the repository:

```toml
[web]
theme = "design/jit-theme.css"
```

The UI links the stylesheet after its own, so an edit shows on the next page
load, with no rebuild. A path outside the repository is refused. The
[configuration reference](../reference/configuration.md#web) describes the key.

The built-in tokens sit in a cascade layer, so a plain `:root` rule overrides a
token in the light and the dark theme alike. To set a token for one theme only,
use the selectors the UI's light theme uses, for the system preference and for
the explicit choice:

```css
/* design/jit-theme.css */
:root {
  --font-ui: "Inter", system-ui, sans-serif;
  --radius-4: 2px;
}

/* The light theme alone. */
@media (prefers-color-scheme: light) {
  :root:not([data-theme="dark"]) { --bg: #fff8e1; --accent: #c2185b; }
}
:root[data-theme="light"] { --bg: #fff8e1; --accent: #c2185b; }
```

Keep text readable on its surfaces in both themes: the built-in colours meet
4.5:1 contrast for text and 3:1 for outlines and marks.

### Tokens

Every colour, font, text size, letter spacing, spacing, and radius in the UI
is one of these custom properties. Colours, `--lv-border`, and `--lv-frame` have
a dark and a light value; the other tokens are shared by both themes.

| Token | Styles |
|-------|--------|
| `--bg` | The page background |
| `--panel` | Side panels and the toolbar |
| `--card` | Cards, chips, and inline code |
| `--group-bg` | Group nodes in the graph |
| `--hover` | A row under the pointer |
| `--paper` | Behind rendered images and HTML documents |
| `--line` | Hairlines between parts |
| `--border` | Outlines of controls and cards |
| `--edge` | Dependency lines in the graph |
| `--text` | Body text |
| `--text-2` | Descriptions and rendered markdown |
| `--muted` | Secondary text and dangling references |
| `--accent` | Links, short ids, and selection |
| `--ready` | The ready state |
| `--progress` | The in-progress state |
| `--backlog` | The backlog state |
| `--gated` | The gated state |
| `--done` | The done state |
| `--rejected` | The rejected state |
| `--archived` | The archived state |
| `--blocked` | Blocked issues and failed gates |
| `--hist` | Completion bars and day marks |
| `--open` | A lane's open-work mark |
| `--span` | A lane's span of closed work |
| `--span-open` | A lane's span while work is open |
| `--on-state` | Text on a bar filled with a state's colour |
| `--window-bg` | The chosen range on the completion chart |
| `--hit` | A selected fragment of a document |
| `--hit-strong` | The selected key of a structured document |
| `--frame-bg` | An open group's frame in the graph |
| `--tv-string` | Strings in structured documents |
| `--tv-number` | Numbers in structured documents |
| `--tv-bool` | Booleans in structured documents |
| `--lv0` | The most strategic declared level |
| `--lv1` | The second declared level |
| `--lv2` | The third declared level |
| `--lv3` | The fourth declared level |
| `--lv4` | The fifth declared level |
| `--lvleaf` | The deepest declared level |
| `--lv-border` | How much of a level's colour a type chip's outline takes |
| `--lv-frame` | How much of a level's colour an open group's frame takes |
| `--font-ui` | The interface font |
| `--font-mono` | Code, short ids, and structured documents |
| `--text-xs` | The smallest text: axes, tick labels, counts |
| `--text-sm` | Most text in lists, details, and the feed |
| `--text-md` | Body text |
| `--text-lg` | Section headings |
| `--text-xl` | Issue and item titles in a detail pane |
| `--text-2xl` | Page titles |
| `--text-card` | Issue titles on graph cards; cards are laid out at this size |
| `--tracking-caps` | Letter spacing of uppercase section labels |
| `--space-1` | Spacing of 1px |
| `--space-2` | Spacing of 2px |
| `--space-3` | Spacing of 3px |
| `--space-4` | Spacing of 4px |
| `--space-5` | Spacing of 5px |
| `--space-6` | Spacing of 6px |
| `--space-8` | Spacing of 8px |
| `--space-10` | Spacing of 10px |
| `--space-12` | Spacing of 12px |
| `--space-14` | Spacing of 14px |
| `--space-16` | Spacing of 16px |
| `--space-18` | Spacing of 18px |
| `--space-20` | Spacing of 20px |
| `--space-24` | Spacing of 24px |
| `--indent-list` | How far each nesting level of a list indents |
| `--radius-1` | Corners of 1px: week bars and day marks |
| `--radius-3` | Corners of 3px: inline code, swatches, and event marks |
| `--radius-4` | Corners of 4px: controls, cards, and bars |
| `--radius-5` | Corners of 5px: graph cards |
| `--radius-6` | Corners of 6px: menus, popovers, and now-column cards |
| `--radius-8` | Corners of 8px: open group frames |
| `--radius-10` | Corners of 10px: chips and label pills |
| `--page-width` | The widest a project page grows |
| `--feed-width` | How much an issue page's text column leaves for its margin on wide screens |

Spacing and radius tokens are named by their built-in size, so a theme that
changes one changes every place that size is used.
