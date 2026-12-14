import { describe, expect, it } from "vitest";
import { loginCommand } from "./ipc";

describe("sign-in commands", () => {
  it("adds only the flags each CLI has", () => {
    expect(loginCommand("claude", "login")).toEqual(["claude", "auth", "login"]);
    expect(loginCommand("claude", "login", "console")).toEqual(["claude", "auth", "login", "--console"]);
    expect(loginCommand("claude", "login", "sso")).toEqual(["claude", "auth", "login", "--sso"]);
    expect(loginCommand("codex", "login", "device_code")).toEqual(["codex", "login", "--device-auth"]);
    // A method the agent does not have, or any method on sign-out, adds nothing.
    expect(loginCommand("codex", "login", "console")).toEqual(["codex", "login"]);
    expect(loginCommand("claude", "login", "device_code")).toEqual(["claude", "auth", "login"]);
    expect(loginCommand("claude", "logout", "console")).toEqual(["claude", "auth", "logout"]);
  });
});
