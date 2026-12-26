import { useState } from "react";
import {
  categoriesTest,
  type CategoriesPage,
  type CategoryRuleTest,
} from "../../api";
import { useSave } from "../../settings/pageState";
import { ruleCondition } from "./rules";
import { categoryName } from "./tree";

function Result({
  result,
  page,
}: {
  result: CategoryRuleTest;
  page: CategoriesPage;
}) {
  const named = (id: number) => {
    const rule = page.rules.find((r) => r.id === id);
    return rule === undefined ? "" : ruleCondition(rule);
  };
  const category = categoryName(page.categories, result.category);
  const level = page.levels[result.productivity] ?? "";
  const others = result.others.filter((id) => id !== result.winner);
  return (
    <>
      <p>
        {result.winner === null ? "No rule matches" : named(result.winner)} →{" "}
        <b>
          {category} · {level}
        </b>
      </p>
      {result.genre !== null && (
        <p className="settings-note">YouTube calls it: {result.genre}</p>
      )}
      {others.length > 0 && (
        <>
          <p className="settings-note">Also matches:</p>
          <ul className="cats-list">
            {others.map((id) => (
              <li key={id} className="settings-hint">
                {named(id)}
              </li>
            ))}
          </ul>
        </>
      )}
    </>
  );
}

/** Shows which rule wins for what is typed. */
export function RulesTest({ page }: { page: CategoriesPage }) {
  const [result, setResult] = useState<CategoryRuleTest | null>(null);
  const { error, save } = useSave();
  return (
    <section className="card settings-card" aria-label="Test a rule">
      <h2>Test a rule</h2>
      <input
        type="search"
        className="control"
        aria-label="Test a rule"
        placeholder="An app, an address or a title, e.g. youtube.com/@mitocw"
        onChange={(e) => {
          const text = e.target.value.trim();
          if (text === "") setResult(null);
          else save(categoriesTest(text), setResult);
        }}
      />
      {result && <Result result={result} page={page} />}
      {error && <p className="error">{error}</p>}
    </section>
  );
}
