import type { Capabilities } from "../../lib/ipc";

export interface Choice {
  value: string;
  label: string;
}

/** Models the installed CLI offers. Empty when it lists none. */
export function modelChoices(caps: Capabilities | null): Choice[] {
  if (!caps) return [];
  if (caps.agent === "codex") return caps.models.map((m) => ({ value: m.id, label: m.label }));
  return caps.model_aliases.map((alias) => ({ value: alias, label: alias }));
}

/**
 * Effort levels valid for the chosen model. For Codex without a model, only
 * levels every listed model accepts (the backend applies the same rule).
 */
export function effortChoices(caps: Capabilities | null, model: string | null): string[] {
  if (!caps) return [];
  if (caps.agent === "claude") return caps.efforts;
  if (!caps.config_override) return [];
  if (model) return caps.models.find((m) => m.id === model)?.efforts ?? [];
  const [first, ...rest] = caps.models;
  if (!first) return [];
  return first.efforts.filter((level) => rest.every((m) => m.efforts.includes(level)));
}

/** Whether Plan mode can be offered by this CLI version. */
export function planAvailable(caps: Capabilities | null): boolean {
  if (!caps) return false;
  return caps.agent === "codex" ? caps.sandbox_modes.includes("read-only") : caps.permission_modes.includes("plan");
}

/** Shows a command for reading, quoting arguments that contain spaces. */
export function displayCommand(program: string, args: string[], env: [string, string][] = []): string {
  const quote = (value: string) => (value === "" || /[\s"'$`\\&|;<>()]/.test(value) ? `'${value.replaceAll("'", "'\\''")}'` : value);
  return [...env.map(([name, value]) => `${name}=${quote(value)}`), ...[program, ...args].map(quote)].join(" ");
}
