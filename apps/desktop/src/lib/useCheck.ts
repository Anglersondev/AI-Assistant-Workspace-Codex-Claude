import { useCallback, useEffect, useRef, useState } from "react";
import { OutsideAppError } from "./ipc";

export type CheckRun<T> =
  | { status: "loading"; value: T }
  | { status: "ready"; value: T }
  | { status: "error"; value: T; reason: "outside_app" | "failed"; detail: string };

/**
 * Runs a backend check on mount and on demand. A refresh keeps the last value
 * while it runs; an older answer that arrives late is dropped. Never invents
 * data: on failure the value goes back to `empty`.
 */
export function useCheck<T>(load: () => Promise<T>, empty: T) {
  const [run, setRun] = useState<CheckRun<T>>({ status: "loading", value: empty });
  const generation = useRef(0);
  const emptyRef = useRef(empty);

  const refresh = useCallback(async () => {
    const mine = ++generation.current;
    setRun((previous) => ({ status: "loading", value: previous.value }));
    try {
      const value = await load();
      if (mine === generation.current) setRun({ status: "ready", value });
    } catch (error) {
      if (mine !== generation.current) return;
      if (error instanceof OutsideAppError) {
        setRun({ status: "error", value: emptyRef.current, reason: "outside_app", detail: "" });
      } else {
        const detail =
          typeof error === "object" && error && "detail" in error ? String((error as { detail: unknown }).detail) : String(error);
        setRun({ status: "error", value: emptyRef.current, reason: "failed", detail });
      }
    }
  }, [load]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  return { run, refresh };
}
