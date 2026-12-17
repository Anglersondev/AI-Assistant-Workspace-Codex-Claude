import { describe, expect, it } from "vitest";
import { createDropRouter, dropText, type DropTarget } from "./fileDrop";

describe("dropText", () => {
  it("escapes paths the way Terminal on macOS types them, with a space after", () => {
    expect(dropText(["/Users/ana/Fotos/praia.png"], false)).toBe("/Users/ana/Fotos/praia.png ");
    expect(dropText(["/Users/ana/Meus Projetos/relatório (final).zip"], false)).toBe("/Users/ana/Meus\\ Projetos/relatório\\ \\(final\\).zip ");
    expect(dropText(["/tmp/a&b;$(id)`x`'q\"*?[1]{2}~!#|<>^\\"], false)).toBe(
      "/tmp/a\\&b\\;\\$\\(id\\)\\`x\\`\\'q\\\"\\*\\?\\[1\\]\\{2\\}\\~\\!\\#\\|\\<\\>\\^\\\\ ",
    );
  });

  it("keeps several files apart and leaves accents and other scripts as they are", () => {
    expect(dropText(["/a/um arquivo.txt", "/b/日本.pdf", "/c/ação"], false)).toBe("/a/um\\ arquivo.txt /b/日本.pdf /c/ação ");
  });

  it("uses single quotes for a name with a line break, which a backslash cannot carry", () => {
    expect(dropText(["/tmp/two\nlines's"], false)).toBe("'/tmp/two\nlines'\\''s' ");
  });

  it("quotes Windows paths only when needed", () => {
    expect(dropText(["C:\\Users\\ana\\foto.png"], true)).toBe("C:\\Users\\ana\\foto.png ");
    expect(dropText(["C:\\Users\\ana\\Meus Projetos\\a&b.zip", "D:\\x"], true)).toBe('"C:\\Users\\ana\\Meus Projetos\\a&b.zip" D:\\x ');
  });

  it("gives nothing for no files", () => {
    expect(dropText([], false)).toBe("");
    expect(dropText([""], true)).toBe("");
  });
});

function target(left: number, top: number, width: number, height: number) {
  const events: string[] = [];
  const element = { getBoundingClientRect: () => ({ left, top, right: left + width, bottom: top + height, width, height }) } as unknown as HTMLElement;
  const value: DropTarget = {
    element,
    onHover: (over) => events.push(over ? "over" : "out"),
    onDrop: (paths) => events.push(`drop:${paths.join(",")}`),
  };
  return { value, events };
}

describe("createDropRouter", () => {
  it("highlights and fills only the session under the pointer, in CSS pixels", () => {
    const router = createDropRouter(() => [2]);
    const left = target(0, 0, 100, 100);
    const right = target(100, 0, 100, 100);
    router.add(left.value);
    router.add(right.value);
    // Physical (150, 20) is CSS (75, 10): the left session.
    router.handle({ type: "enter", paths: ["/a"], position: { x: 150, y: 20 } });
    router.handle({ type: "over", position: { x: 160, y: 20 } });
    router.handle({ type: "over", position: { x: 300, y: 20 } });
    router.handle({ type: "drop", paths: ["/a", "/b"], position: { x: 300, y: 20 } });
    expect(left.events).toEqual(["over", "out"]);
    expect(right.events).toEqual(["over", "out", "drop:/a,/b"]);
  });

  it("drops outside every session do nothing, and leaving clears the highlight", () => {
    const router = createDropRouter(() => [1]);
    const only = target(0, 0, 50, 50);
    router.add(only.value);
    router.handle({ type: "over", position: { x: 10, y: 10 } });
    router.handle({ type: "leave" });
    router.handle({ type: "drop", paths: ["/a"], position: { x: 500, y: 500 } });
    expect(only.events).toEqual(["over", "out"]);
  });

  it("a hidden view and a removed one receive nothing", () => {
    const router = createDropRouter(() => [1]);
    const hidden = target(0, 0, 0, 0);
    const gone = target(0, 0, 50, 50);
    router.add(hidden.value);
    const remove = router.add(gone.value);
    remove();
    router.handle({ type: "drop", paths: ["/a"], position: { x: 0, y: 0 } });
    expect(hidden.events).toEqual([]);
    expect(gone.events).toEqual([]);
    expect(router.size).toBe(1);
  });

  it("finds the session whether the window reports points or physical pixels", () => {
    // A Retina Mac reports points; Windows reports physical pixels.
    const router = createDropRouter(() => [1, 2]);
    const left = target(0, 0, 100, 100);
    const right = target(100, 0, 100, 100);
    router.add(left.value);
    router.add(right.value);
    router.handle({ type: "drop", paths: ["/points"], position: { x: 150, y: 20 } });
    router.handle({ type: "drop", paths: ["/physical"], position: { x: 390, y: 40 } });
    expect(left.events).toEqual([]);
    expect(right.events).toEqual(["drop:/points", "drop:/physical"]);
  });
});
