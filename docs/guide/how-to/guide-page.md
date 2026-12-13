# Write a page of this guide

```admonish abstract title="In short"
- A page is a Markdown file plus a line in `docs/SUMMARY.md`.
- It has a fixed frame: "In short" at the top, "Read next" at the bottom.
- Code that names its file is compared with the file. If the code changes, the build complains.
- `pnpm docs:serve` shows your page while you write.
```

## Steps

1. Create the file, for example `docs/guide/features/my-page.md`.
2. Add a line to `docs/SUMMARY.md`. A page that isn't there is an error.
3. In `app/`: `pnpm docs:serve`. The page renews itself when you save.
4. At the end: `pnpm docs:build`. It checks links, frame and quoted code.

## The frame

~~~markdown
# Title

```admonish abstract title="In short"
- Three to five lines. Whoever reads only this knows the main thing.
```

## First section

…

## Read next

- [Another page](other.md)
~~~

Other boxes: `question` for "Why…?", `warning` for "Watch out", `tip` for "If you know Java", `info` for "Planned".

## Quoting code

A line with only the name of the file in backticks and a colon, an empty line, then the code. Every line must be in that file. A comment with only `…` stands for lines you left out.

If the code is **not** in the repo, as in a recipe, put the file's name into a sentence instead. Then nothing is compared.

## How to write

- For somebody who sees the project for the first time. Explain a word where it first appears, or link to the [glossary](../glossary/tracking.md).
- Short sentences. An example with times and rows says more than a rule.
- One or two screens. If it gets longer, make two pages.
- Check each claim in the code. What sounds right isn't always right.

## Diagrams

A code block with `mermaid` becomes a picture. Keep it under ten boxes, or it can't be read on a phone.

```admonish warning title="Watch out"
A link to a page of the [Planned](../planned/overview.md) section should say that it is planned. Nobody should look for a button that doesn't exist.
```

## Read next

- [Welcome](../../index.md): how the guide is built up
- [Where to find what](../start/folders.md)
