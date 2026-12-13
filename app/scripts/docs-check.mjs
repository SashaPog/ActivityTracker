// @ts-check
// What `pnpm docs:build` checks of the guide, so that it doesn't rot:
// - every link and anchor leads somewhere, and nothing is loaded from the
//   network;
// - every page is in the sidebar, and has its "In short" and "Read next";
// - code that is quoted from a file is still in that file.
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { ROOT } from "./quality/repo.mjs";

/** @param {string} path */
const read = (path) => readFileSync(path, "utf8").replaceAll("\r\n", "\n");

/**
 * All files of a kind below a folder.
 * @param {string} dir
 * @param {string} ending
 */
const files = (dir, ending) =>
  readdirSync(dir, { recursive: true, withFileTypes: true })
    .filter((f) => f.isFile() && f.name.endsWith(ending))
    .map((f) => join(f.parentPath, f.name));

/**
 * Quoted code looks like this: a line with only the file's name in
 * backticks and a colon, an empty line, the code. Each of its lines has to
 * be in the file; `…` alone or in a comment stands for lines left out.
 * @param {string} text
 */
function* quotes(text) {
  const quote = /^`([\w./-]+\.\w+)`:\n\n```\w*\n([\s\S]*?)^```$/gm;
  for (const [, file = "", code = ""] of text.matchAll(quote)) {
    const lines = code.split("\n").map((line) => line.trim());
    yield { file, lines: lines.filter((l) => l && !/^\W*…$/.test(l)) };
  }
}

/** @param {string} text */
function staleQuotes(text) {
  return [...quotes(text)].flatMap(({ file, lines }) => {
    const path = join(ROOT, file);
    if (!existsSync(path)) return [`quotes ${file}, which doesn't exist`];
    const there = new Set(
      read(path)
        .split("\n")
        .map((line) => line.trim()),
    );
    return lines
      .filter((line) => !there.has(line))
      .map((line) => `not in ${file} any more: ${line}`);
  });
}

/**
 * @param {string} docs
 * @param {string} page
 * @param {string} summary
 */
function pageProblems(docs, page, summary) {
  const name = relative(docs, page).replaceAll("\\", "/");
  const text = read(page);
  return [
    ...(summary.includes(`(${name})`) ? [] : ["not in docs/SUMMARY.md"]),
    ...(text.includes('title="In short"') ? [] : ['has no "In short" box']),
    ...(text.includes("\n## Read next\n") ? [] : ['has no "Read next"']),
    ...staleQuotes(text),
  ].map((problem) => `docs/${name}: ${problem}`);
}

/** @param {string} html */
const idsOf = (html) =>
  new Set([...html.matchAll(/\sid="([^"]+)"/g)].map(([, id]) => id));

/**
 * What is wrong with one link; `undefined`: nothing.
 * @param {string} from the page it is on
 * @param {string} link
 */
function linkProblem(from, link) {
  const [path = "", anchor] = decodeURI(link).split("#");
  let target = path === "" ? from : resolve(dirname(from), path);
  if (!existsSync(target)) return `dead link: ${link}`;
  if (statSync(target).isDirectory()) target = join(target, "index.html");
  if (!anchor || !target.endsWith(".html")) return undefined;
  return idsOf(read(target)).has(anchor) ? undefined : `no anchor: ${link}`;
}

/**
 * @param {string} site
 * @param {string} page
 */
function htmlProblems(site, page) {
  const html = read(page);
  const loaded =
    /<(?:link|script|img|iframe)\b[^>]*\s(?:href|src)="(?:https?:)?\/\/[^"]*"/g;
  const remote = [...html.matchAll(loaded)].map(([tag]) => `remote: ${tag}`);
  const links = [...html.matchAll(/<a\b[^>]*\shref="([^"]+)"/g)]
    .map(([, href = ""]) => href)
    .filter((href) => !/^(?:[a-z]+:|\/\/)/.test(href));
  const dead = links.flatMap((link) => linkProblem(page, link) ?? []);
  return [...remote, ...dead].map(
    (problem) => `${relative(site, page)}: ${problem}`,
  );
}

/**
 * Everything that is wrong, one line each.
 * @param {string} docs the sources
 * @param {string} site the built site
 */
export function checkSite(docs, site) {
  const summary = read(join(docs, "SUMMARY.md"));
  const pages = ["guide", "decisions"]
    .map((dir) => join(docs, dir))
    .filter((dir) => existsSync(dir))
    .flatMap((dir) => files(dir, ".md"))
    .concat(join(docs, "index.md"));
  // rustdoc checks its own links; 404.html has them from the root.
  const api = join(site, "api");
  const html = files(site, ".html").filter(
    (f) => !f.startsWith(api) && !f.endsWith("404.html"),
  );
  return [
    ...pages.flatMap((page) => pageProblems(docs, page, summary)),
    ...html.flatMap((page) => htmlProblems(site, page)),
  ];
}
