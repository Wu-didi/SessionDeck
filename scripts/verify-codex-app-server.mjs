import { spawn } from "node:child_process";
import readline from "node:readline";

const child = spawn("codex", ["app-server", "--stdio"], {
  stdio: ["pipe", "pipe", "pipe"],
});

let nextId = 1;
const pending = new Map();
const lines = readline.createInterface({ input: child.stdout });

lines.on("line", (line) => {
  let message;
  try { message = JSON.parse(line); } catch { return; }
  if (message.id == null) return;
  const request = pending.get(Number(message.id));
  if (!request) return;
  pending.delete(Number(message.id));
  if (message.error) request.reject(new Error(message.error.message || "Unknown App Server error"));
  else request.resolve(message.result);
});

function request(method, params) {
  const id = nextId++;
  const response = new Promise((resolve, reject) => pending.set(id, { resolve, reject }));
  child.stdin.write(`${JSON.stringify({ method, id, params })}\n`);
  return response;
}

function notify(method) {
  child.stdin.write(`${JSON.stringify({ method })}\n`);
}

async function listAll(archived) {
  const sessions = [];
  let cursor = null;
  do {
    const page = await request("thread/list", {
      cursor,
      limit: 100,
      sortKey: "updated_at",
      sortDirection: "desc",
      archived,
    });
    sessions.push(...page.data);
    cursor = page.nextCursor;
  } while (cursor && sessions.length < 5000);
  return sessions;
}

function projectName(cwd) {
  if (!cwd) return "missing";
  return cwd.replaceAll("\\", "/").split("/").filter(Boolean).at(-1) || "root";
}

try {
  const initialized = await request("initialize", {
    clientInfo: { name: "sessiondeck-verifier", title: "SessionDeck verifier", version: "0.1.0" },
    capabilities: { experimentalApi: false, requestAttestation: false },
  });
  notify("initialized");
  const [active, archived] = await Promise.all([listAll(false), listAll(true)]);
  const sessions = [...active, ...archived];
  const coverage = {
    total: sessions.length,
    active: active.length,
    archived: archived.length,
    named: sessions.filter((session) => Boolean(session.name)).length,
    withPreview: sessions.filter((session) => Boolean(session.preview)).length,
    withCwd: sessions.filter((session) => Boolean(session.cwd)).length,
    withGitBranch: sessions.filter((session) => Boolean(session.gitInfo?.branch)).length,
    withTimestamps: sessions.filter((session) => session.createdAt && session.updatedAt).length,
  };
  const samples = active.slice(0, 5).map((session) => ({
    idPrefix: session.id.slice(0, 8),
    explicitlyNamed: Boolean(session.name),
    projectFallback: projectName(session.cwd),
    hasPreview: Boolean(session.preview),
    hasBranch: Boolean(session.gitInfo?.branch),
    hasUpdatedAt: Boolean(session.updatedAt),
  }));
  console.log(JSON.stringify({
    server: initialized.userAgent,
    codexHomeAvailable: Boolean(initialized.codexHome),
    coverage,
    samples,
  }, null, 2));
} catch (error) {
  console.error(error instanceof Error ? error.message : String(error));
  process.exitCode = 1;
} finally {
  child.stdin.end();
  child.kill();
}
