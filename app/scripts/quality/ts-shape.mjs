// @ts-check
// Sizes of the TypeScript and JavaScript code, read from its syntax tree.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import ts from "typescript";
import { ROOT } from "./repo.mjs";

/**
 * @typedef {import("./repo.mjs").FnShape} FnShape
 * @typedef {{name: string, line: number, props: number}} Component
 * @typedef {{lines: number, fns: FnShape[], components: Component[]}} TsFile
 */

export const isTestFile = (/** @type {string} */ file) =>
  /\.test\.tsx?$/.test(file);

/** @param {string} file from the repo root */
export const tsShape = (file) =>
  shapeOf(file, readFileSync(join(ROOT, file), "utf8"));

/**
 * @param {string} file
 * @param {string} text
 * @returns {TsFile}
 */
export function shapeOf(file, text) {
  const tree = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true);
  const lineOf = (/** @type {number} */ pos) =>
    tree.getLineAndCharacterOfPosition(pos).line + 1;
  /** @type {TsFile} */
  const shape = { lines: lineCount(text), fns: [], components: [] };

  /** @param {ts.Node} node @param {string[]} path */
  function walk(node, path) {
    const name = ts.isFunctionLike(node) ? functionName(node) : undefined;
    const inner = name === undefined ? path : [...path, name];
    if (name !== undefined && "body" in node && node.body) {
      const start = lineOf(node.getStart(tree));
      const end = lineOf(node.end);
      const test = isTestFile(file);
      shape.fns.push({ name: inner.join("/"), start, end, test });
      if (file.endsWith(".tsx") && /^[A-Z]/.test(name)) {
        const props = propCount(/** @type {ts.FunctionLike} */ (node), tree);
        shape.components.push({ name, line: start, props });
      }
    }
    ts.forEachChild(node, (child) => {
      walk(child, inner);
    });
  }
  walk(tree, []);
  return shape;
}

/** @param {string} text */
export const lineCount = (text) => text.replace(/\n$/, "").split("\n").length;

/**
 * Its own name, or the variable, property or call it is given to.
 * @param {ts.SignatureDeclaration} node
 */
function functionName(node) {
  if (node.name) return node.name.getText();
  const parent = node.parent;
  if (ts.isVariableDeclaration(parent) || ts.isPropertyAssignment(parent)) {
    return parent.name.getText();
  }
  if (ts.isJsxExpression(parent) && ts.isJsxAttribute(parent.parent)) {
    return parent.parent.name.getText();
  }
  if (ts.isCallExpression(parent)) {
    return `${parent.expression.getText().replace(/\s+/g, "").slice(-40)}()`;
  }
  return "(anonymous)";
}

/**
 * The props a component takes: the members of the type of its parameter, or
 * the names it takes out of it if that type is not in this file.
 * @param {ts.FunctionLike} node
 * @param {ts.SourceFile} tree
 */
function propCount(node, tree) {
  const param = node.parameters[0];
  if (!param) return 0;
  const typed = param.type ? memberCount(param.type, tree) : 0;
  const taken = ts.isObjectBindingPattern(param.name)
    ? param.name.elements.length
    : 0;
  return Math.max(typed, taken);
}

/**
 * @param {ts.Node} type
 * @param {ts.SourceFile} tree
 * @returns {number}
 */
function memberCount(type, tree) {
  if (ts.isTypeLiteralNode(type)) return type.members.length;
  if (ts.isIntersectionTypeNode(type)) {
    return type.types.reduce((sum, t) => sum + memberCount(t, tree), 0);
  }
  if (!ts.isTypeReferenceNode(type)) return 0;
  const name = type.typeName.getText();
  for (const s of tree.statements) {
    if (ts.isInterfaceDeclaration(s) && s.name.text === name) {
      return s.members.length;
    }
    if (ts.isTypeAliasDeclaration(s) && s.name.text === name) {
      return memberCount(s.type, tree);
    }
  }
  return 0;
}
