/**
 * Files dragged from Finder, Explorer or a file manager onto a session.
 *
 * The window, not the page, receives the drop (Tauri hands over each file's
 * full path; a web page would only see names). Like Terminal on macOS, the
 * session under the pointer gets the paths typed in, escaped so a shell or
 * an agent reads each one as a single path, with a space after them.
 */
import { insideApp } from "../../lib/ipc";

/** Characters a POSIX shell would treat specially; Terminal on macOS puts a backslash before each one. */
const POSIX_SPECIAL = /[ \t!"#$&'()*,;<=>?[\\\]^`{|}~]/g;
/** Characters `cmd.exe` and PowerShell treat specially; Windows Terminal quotes such paths. */
const WINDOWS_SPECIAL = /[\s&()[\]{}^=;!'+,`~%]/;

function quotePosix(path: string): string {
  // A line break cannot be written with backslashes; single quotes keep it.
  if (/[\x00-\x1f\x7f]/.test(path)) return `'${path.replace(/'/g, `'\\''`)}'`;
  return path.replace(POSIX_SPECIAL, "\\$&");
}

function quoteWindows(path: string): string {
  // Windows file names cannot contain double quotes, so wrapping is enough.
  return WINDOWS_SPECIAL.test(path) ? `"${path}"` : path;
}

/** The text a session receives for dropped files: each path escaped, then a space. */
export function dropText(paths: readonly string[], windows: boolean): string {
  const quote = windows ? quoteWindows : quotePosix;
  const parts = paths.filter((path) => path.length > 0).map(quote);
  return parts.length ? `${parts.join(" ")} ` : "";
}

export function isWindows(): boolean {
  return typeof navigator !== "undefined" && /Win/.test(navigator.platform || navigator.userAgent);
}

/** A place files can be dropped on: one terminal view. */
export interface DropTarget {
  element: HTMLElement;
  /** Whether files are being dragged over this target right now. */
  onHover: (over: boolean) => void;
  onDrop: (paths: string[]) => void;
}

/** What the window reports while files are dragged over it (Tauri's DragDropEvent). */
export type DragDrop =
  | { type: "enter"; paths: string[]; position: { x: number; y: number } }
  | { type: "over"; position: { x: number; y: number } }
  | { type: "drop"; paths: string[]; position: { x: number; y: number } }
  | { type: "leave" };

/**
 * Sends window drag events to the target under the pointer. The page lays
 * out in CSS pixels, and the position is divided by each of `scales` in turn
 * until it falls on a target: Tauri calls it physical, which holds on
 * Windows, but macOS and Linux report points (CSS pixels) under that name.
 */
export function createDropRouter(scales: () => readonly number[]) {
  const targets = new Set<DropTarget>();
  let hovered: DropTarget | null = null;

  const hover = (next: DropTarget | null) => {
    if (next === hovered) return;
    hovered?.onHover(false);
    hovered = next;
    next?.onHover(true);
  };

  const at = (position: { x: number; y: number }): DropTarget | null => {
    for (const ratio of scales()) {
      const x = position.x / (ratio || 1);
      const y = position.y / (ratio || 1);
      for (const target of targets) {
        const box = target.element.getBoundingClientRect();
        if (box.width > 0 && box.height > 0 && x >= box.left && x <= box.right && y >= box.top && y <= box.bottom) return target;
      }
    }
    return null;
  };

  return {
    get size() {
      return targets.size;
    },
    add(target: DropTarget) {
      targets.add(target);
      return () => {
        targets.delete(target);
        if (hovered === target) hovered = null;
      };
    },
    handle(event: DragDrop) {
      if (event.type === "leave") return hover(null);
      const target = at(event.position);
      if (event.type !== "drop") return hover(target);
      hover(null);
      if (target && event.paths.length) target.onDrop(event.paths);
    },
  };
}

const router = createDropRouter(() => {
  const ratio = typeof window === "undefined" ? 1 : window.devicePixelRatio || 1;
  return isWindows() ? [ratio, 1] : [1, ratio];
});
/** The window listener, started with the first terminal and stopped with the last. */
let listening: Promise<(() => void) | null> | null = null;

async function listen(): Promise<(() => void) | null> {
  try {
    const { getCurrentWebview } = await import("@tauri-apps/api/webview");
    return await getCurrentWebview().onDragDropEvent((event) => router.handle(event.payload));
  } catch {
    return null;
  }
}

/** Lets `target` receive dropped files. Returns the function that stops it. */
export function registerDropTarget(target: DropTarget): () => void {
  const remove = router.add(target);
  if (!listening && insideApp()) listening = listen();
  return () => {
    remove();
    if (router.size === 0 && listening) {
      const stopping = listening;
      listening = null;
      void stopping.then((stop) => stop?.());
    }
  };
}
