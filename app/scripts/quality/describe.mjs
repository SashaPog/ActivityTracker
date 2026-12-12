// @ts-check
// Findings as text.

/** @param {import("./baseline.mjs").Grouped} f */
export function describe(f) {
  const more =
    f.was === undefined
      ? ""
      : ` [was ${String(f.was)}, now ${String(f.value)}: an old violation may not grow]`;
  return `${f.file}:${String(f.line)} ${f.name}\n    ${f.rule}: ${f.message}${more}`;
}

/** @param {import("./baseline.mjs").Entry} e */
export const describeOld = (e) => `${e.file} ${e.name}: ${e.rule} (${e.audit})`;
