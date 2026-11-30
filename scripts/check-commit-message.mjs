#!/usr/bin/env node
// Rejects signatures and marks of automated (AI) tools in commit messages, PR titles and PR
// bodies (AGENTS.md section 11). Only trailers and attribution lines are inspected, so a
// message that merely mentions a tool name in another context is accepted.
//
// Usage:
//   node scripts/check-commit-message.mjs <file>        read the message from a file
//   node scripts/check-commit-message.mjs --text "msg"  check the given text
//   node scripts/check-commit-message.mjs -            read the message from standard input
import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const AI_TOOLS =
  "claude|anthropic|copilot|chatgpt|openai|gpt-?\\d*|gemini|cursor|codeium|windsurf|tabnine|codex|aider|devin|bard";
const AI_TOOL_PATTERN = new RegExp(`\\b(?:${AI_TOOLS})\\b`, "i");
const COAUTHOR_TRAILER = /^\s*co-authored-by\s*:\s*(.+)$/i;
const GENERATED_BY_LINE = new RegExp(
  `^[\\s\\p{P}\\p{S}]*(?:generated|created|written|authored|made|assisted)\\s+(?:with|by|using)\\b.*\\b(?:${AI_TOOLS})\\b`,
  "iu",
);
const ROBOT_ATTRIBUTION_LINE = /^\s*\u{1F916}.*\b(?:generated|created|co-authored|written|powered|with|by)\b/iu;
// `git commit -v` appends a diff after this marker; it is not part of the message.
const SCISSORS_LINE = /^# -+ >8 -+$/;

/** Lines of the message that count: no git comments, nothing after the scissors line. */
function messageLines(text) {
  const lines = [];
  for (const line of text.split(/\r?\n/)) {
    if (SCISSORS_LINE.test(line)) break;
    if (!line.startsWith("#")) lines.push(line);
  }
  return lines;
}

/** Describes why a line is a tool attribution, or returns null when it is fine. */
function attributionProblem(line) {
  const trailer = COAUTHOR_TRAILER.exec(line);
  if (trailer && AI_TOOL_PATTERN.test(trailer[1])) {
    return `co-author trailer names an automated tool: "${line.trim()}"`;
  }
  if (GENERATED_BY_LINE.test(line)) {
    return `attribution line names an automated tool: "${line.trim()}"`;
  }
  if (ROBOT_ATTRIBUTION_LINE.test(line)) {
    return `robot-emoji attribution line: "${line.trim()}"`;
  }
  return null;
}

/**
 * Returns the problems found in a commit message (or PR title/body).
 * @param {string} text
 * @returns {string[]}
 */
export function findProblems(text) {
  return messageLines(text)
    .map((line, index) => ({ index, problem: attributionProblem(line) }))
    .filter(({ problem }) => problem !== null)
    .map(({ index, problem }) => `line ${index + 1}: ${problem}`);
}

function readInput(args) {
  const [first, second] = args;
  if (first === "--text") return second ?? "";
  if (first === "-") return readFileSync(0, "utf8");
  if (first && existsSync(first)) return readFileSync(first, "utf8");
  console.error("Usage: check-commit-message.mjs <file> | --text <message> | -");
  process.exit(2);
}

function main() {
  const problems = findProblems(readInput(process.argv.slice(2)));
  if (problems.length === 0) return;
  console.error("Commit message check FAILED: signatures or marks of automated tools are not allowed.");
  for (const problem of problems) console.error(`  - ${problem}`);
  console.error("Remove those lines and try again. See AGENTS.md section 11.");
  process.exit(1);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
