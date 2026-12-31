import "./switch.css";

const DATA = [
  [null, "Lots of data"],
  ["empty", "New install"],
  ["slow", "Slow load"],
] as const;

const TOGGLES = [
  ["ledger", "Ledger"],
  ["still", "No motion"],
] as const;

/** Opens the design again with another option; the rest stays as it was. */
function open(change: (options: URLSearchParams) => void) {
  const options = new URLSearchParams(location.search);
  change(options);
  location.search = options.toString();
}

/** `?still`: as if Windows had its animations off. */
export function stopMotion() {
  const ask = window.matchMedia.bind(window);
  const isMotion = (query: string) => query.includes("reduced-motion");
  window.matchMedia = (query) => ask(isMotion(query) ? "all" : query);
  const style = document.createElement("style");
  style.textContent =
    "*{transition:none!important}*:not(.bone){animation:none!important}" +
    ".bone{animation:bone-in 1ms .15s both!important}";
  document.head.append(style);
}

/** What the design shows: which data, and with or without motion. */
export function Switch({ options }: { options: URLSearchParams }) {
  return (
    <div className="design-switch" data-marker>
      {DATA.map(([key, label]) => (
        <button
          key={label}
          type="button"
          aria-pressed={
            key === null
              ? !options.has("empty") && !options.has("slow")
              : options.has(key)
          }
          onClick={() => {
            open((o) => {
              o.delete("empty");
              o.delete("slow");
              if (key !== null) o.set(key, "");
            });
          }}
        >
          {label}
        </button>
      ))}
      {TOGGLES.map(([key, label]) => (
        <button
          key={key}
          type="button"
          aria-pressed={options.has(key)}
          onClick={() => {
            open((o) => {
              if (o.has(key)) o.delete(key);
              else o.set(key, "");
            });
          }}
        >
          {label}
        </button>
      ))}
    </div>
  );
}
