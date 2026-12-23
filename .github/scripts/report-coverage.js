import fs from "node:fs";
import path from "node:path";

const PACKAGES = [
  { name: "@frank/web", slug: "web" },
  { name: "frank-api", slug: "frank-api" },
];

const MARKER = "<!-- frank-monorepo-coverage-report -->";

const PREFIX_HANDLERS = {
  "BRF:": (stats, val) => {
    stats.branchesFound += val;
  },
  "BRH:": (stats, val) => {
    stats.branchesHit += val;
  },
  "FNF:": (stats, val) => {
    stats.functionsFound += val;
  },
  "FNH:": (stats, val) => {
    stats.functionsHit += val;
  },
  "LF:": (stats, val) => {
    stats.linesFound += val;
  },
  "LH:": (stats, val) => {
    stats.linesHit += val;
  },
};

const parseLcov = (content) => {
  const stats = {
    branchesFound: 0,
    branchesHit: 0,
    functionsFound: 0,
    functionsHit: 0,
    linesFound: 0,
    linesHit: 0,
  };

  for (const line of content.split("\n")) {
    const colonIndex = line.indexOf(":");
    if (colonIndex !== -1) {
      const prefix = line.slice(0, colonIndex + 1);
      const handler = PREFIX_HANDLERS[prefix];
      if (handler) {
        handler(stats, Number.parseInt(line.slice(colonIndex + 1), 10));
      }
    }
  }

  // biome-ignore lint/suspicious/noUnnecessaryConditions: can be 0
  const linePct = stats.linesFound
    ? ((stats.linesHit / stats.linesFound) * 100).toFixed(2)
    : "100.00";
  // biome-ignore lint/suspicious/noUnnecessaryConditions: can be 0
  const fnPct = stats.functionsFound
    ? ((stats.functionsHit / stats.functionsFound) * 100).toFixed(2)
    : "100.00";
  // biome-ignore lint/suspicious/noUnnecessaryConditions: can be 0
  const brPct = stats.branchesFound
    ? ((stats.branchesHit / stats.branchesFound) * 100).toFixed(2)
    : "100.00";

  return {
    brPct,
    fnPct,
    linePct,
    ...stats,
  };
};

const MIN_GLOBAL_COVERAGE = 85;

const getStatusBadge = (pct) => {
  const val = Number.parseFloat(pct);
  if (val >= MIN_GLOBAL_COVERAGE) {
    return "🟢";
  }
  if (val >= 75) {
    return "🟡";
  }
  return "🔴";
};

const collectCoverageStats = () => {
  let tableRows = "";
  let totalLinesFound = 0;
  let totalLinesHit = 0;
  let totalFnsFound = 0;
  let totalFnsHit = 0;

  for (const pkg of PACKAGES) {
    const lcovPath = path.join(
      "coverage-artifacts",
      `coverage-${pkg.slug}`,
      "lcov.info",
    );
    if (fs.existsSync(lcovPath)) {
      const stats = parseLcov(fs.readFileSync(lcovPath, "utf8"));
      tableRows += `| ${getStatusBadge(stats.linePct)} \`${pkg.name}\` | **${stats.linePct}%** (${stats.linesHit}/${stats.linesFound}) | ${stats.fnPct}% (${stats.functionsHit}/${stats.functionsFound}) |\n`;
      totalLinesFound += stats.linesFound;
      totalLinesHit += stats.linesHit;
      totalFnsFound += stats.functionsFound;
      totalFnsHit += stats.functionsHit;
    } else {
      tableRows += `| ⚠️ \`${pkg.name}\` | *No coverage reported* | - |\n`;
    }
  }

  const totalLinePct = totalLinesFound
    ? ((totalLinesHit / totalLinesFound) * 100).toFixed(2)
    : "100.00";
  const totalFnPct = totalFnsFound
    ? ((totalFnsHit / totalFnsFound) * 100).toFixed(2)
    : "100.00";

  const globalFailures = [];
  if (Number.parseFloat(totalLinePct) < MIN_GLOBAL_COVERAGE) {
    globalFailures.push(`Lines (${totalLinePct}%)`);
  }
  if (Number.parseFloat(totalFnPct) < MIN_GLOBAL_COVERAGE) {
    globalFailures.push(`Functions (${totalFnPct}%)`);
  }

  return {
    globalFailures,
    tableRows,
    totalFnPct,
    totalFnsFound,
    totalFnsHit,
    totalLinePct,
    totalLinesFound,
    totalLinesHit,
  };
};

const buildCoverageMarkdown = (stats) => {
  const thresholdNote =
    stats.globalFailures.length === 0
      ? `> ✅ **Global coverage meets minimum ${MIN_GLOBAL_COVERAGE}% threshold (Lines & Functions).**`
      : `> ❌ **Global coverage threshold (${MIN_GLOBAL_COVERAGE}%) not met for:** ${stats.globalFailures.join(", ")}`;

  return [
    MARKER,
    "## 📊 Code Coverage Summary",
    "",
    thresholdNote,
    "",
    "| Package | Lines | Functions |",
    "| :--- | :--- | :--- |",
    stats.tableRows.trim(),
    `| **Total** | **${stats.totalLinePct}%** (${stats.totalLinesHit}/${stats.totalLinesFound}) | **${stats.totalFnPct}%** (${stats.totalFnsHit}/${stats.totalFnsFound}) |`,
    "",
    "*Generated automatically across all monorepo test runners (LCOV).*",
  ].join("\n");
};

const syncPrComment = async ({ github, context, body }) => {
  const issueNumber = context.issue?.number;
  if (!issueNumber) {
    return;
  }
  const { data: comments } = await github.rest.issues.listComments({
    issue_number: issueNumber,
    owner: context.repo.owner,
    repo: context.repo.repo,
  });

  const existingComment = comments.find((c) => c.body?.includes(MARKER));
  if (existingComment) {
    await github.rest.issues.updateComment({
      body,
      comment_id: existingComment.id,
      owner: context.repo.owner,
      repo: context.repo.repo,
    });
  } else {
    await github.rest.issues.createComment({
      body,
      issue_number: issueNumber,
      owner: context.repo.owner,
      repo: context.repo.repo,
    });
  }
};

export const reportCoverage = async ({ github, context }) => {
  const stats = collectCoverageStats();
  const body = buildCoverageMarkdown(stats);
  await syncPrComment({ body, context, github });

  if (stats.globalFailures.length > 0) {
    throw new Error(
      `Global coverage minimum ${MIN_GLOBAL_COVERAGE}% not met for: ${stats.globalFailures.join(", ")}`,
    );
  }
};
