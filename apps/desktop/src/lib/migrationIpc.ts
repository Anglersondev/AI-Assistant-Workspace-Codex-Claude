/**
 * Bringing over what version 1 ("Assistente IA") remembered. Mirrors
 * `aiw_core::migration`; the backend reads only an allow-list of version 1's
 * files and never its credentials.
 */
import { call } from "./ipc";
import type { Profile } from "./workspaceIpc";

export interface V1Project {
  path: string;
  exists: boolean;
  recent: boolean;
  favorite: boolean;
  last_opened: number;
  profile: Profile;
}

export type LeftKind = "usage_cache" | "rtk_switches" | "project_checks" | "other_options";

export interface V1Found {
  sources: string[];
  projects: V1Project[];
  parent: string | null;
  /** "en", "pt-BR", "es" or "auto". */
  language: string | null;
  left_out: { what: LeftKind; count: number }[];
}

export interface Imported {
  added: number;
  already_listed: number;
  favorites: number;
  profiles: number;
  missing: number;
  over_limit: number;
}

export const migrationIpc = {
  available: () => call<boolean>("migration_available"),
  /** `dir` is a folder the person picked; without it, every usual place. */
  scan: (dir: string | null) => call<V1Found>("migration_scan", { dir }),
  apply: (dir: string | null, paths: string[], profiles: boolean) => call<Imported>("migration_apply", { dir, paths, profiles }),
};

export function isEmpty(found: V1Found): boolean {
  return found.projects.length === 0 && !found.parent && !found.language;
}
