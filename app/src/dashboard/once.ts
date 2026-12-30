/** Asks that run at the same time under the same key are one ask. */
const inFlight = new Map<string, Promise<unknown>>();

export function once<T>(key: string, ask: () => Promise<T>): Promise<T> {
  const running = inFlight.get(key) as Promise<T> | undefined;
  if (running) return running;
  const started = ask().finally(() => {
    inFlight.delete(key);
  });
  inFlight.set(key, started);
  return started;
}
