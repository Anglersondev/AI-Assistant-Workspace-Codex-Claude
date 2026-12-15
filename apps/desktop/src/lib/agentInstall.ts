export const AGENT_INSTALL = {
  codex: { unix: "curl -fsSL https://chatgpt.com/codex/install.sh | sh", windows: "npm install -g @openai/codex@latest" },
  claude: { unix: "curl -fsSL https://claude.ai/install.sh | bash", windows: "irm https://claude.ai/install.ps1 | iex" },
};
