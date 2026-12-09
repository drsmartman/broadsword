import {
  sampleBranches,
  sampleCatalogTree,
  sampleCreateBranch,
  sampleContextDiff,
  sampleDiff,
  samplePrReport,
  sampleSql,
  sampleSwitchBranch,
  sampleValidation,
  sampleWorkspace,
} from "./sample";

export type WorkspaceInfo = {
  name: string;
  root: string;
  project_schema_version: number | null;
  context_schema_version: number | null;
  storage_kinds: string[];
  project_yaml: string;
  context_yaml: string;
  healthy: boolean;
  current_branch: string;
};

export type ValidationIssue = {
  path: string;
  message: string;
};

export type ValidationReport = {
  ok: boolean;
  project_ok: boolean;
  context_ok: boolean;
  issues: ValidationIssue[];
};

export type BranchInfo = {
  name: string;
  parent: string | null;
  created_at: string;
  is_current: boolean;
  recorded?: boolean;
  local?: boolean;
};

export type TableInfo = {
  namespace: string;
  name: string;
  snapshot_id: number | null;
  schema: { name: string; type: string }[];
  files: string[];
};

export type CatalogTree = {
  branch: string;
  namespaces: { name: string; tables: TableInfo[] }[];
};

export type BranchDiffEntry = {
  namespace: string;
  table: string;
  base_snapshot: number | null;
  branch_snapshot: number | null;
  main_snapshot: number | null;
  status: string;
};

export type SqlResponse = {
  branch: string;
  columns: string[];
  rows: unknown[][];
  row_count: number;
  committed_tables?: string[];
};

export type DataMode = "unknown" | "live" | "sample";

const BRANCH_KEY = "broadsword.branch";

let dataMode: DataMode = "unknown";

export function getDataMode(): DataMode {
  return dataMode;
}

export function getStoredBranch(): string | null {
  return localStorage.getItem(BRANCH_KEY);
}

export function setStoredBranch(branch: string) {
  localStorage.setItem(BRANCH_KEY, branch);
}

class ApiError extends Error {}

function branchHeaders(branch?: string): HeadersInit {
  const b = branch || getStoredBranch();
  return b ? { "X-Broadsword-Branch": b } : {};
}

async function readJson<T>(res: Response): Promise<T> {
  const text = await res.text();
  let body: unknown;
  try {
    body = text ? JSON.parse(text) : null;
  } catch {
    throw new SyntaxError("response was not JSON");
  }
  if (!res.ok) {
    const message =
      body && typeof body === "object" && "error" in body
        ? String((body as { error: unknown }).error)
        : `request failed: ${res.status}`;
    throw new ApiError(message);
  }
  return body as T;
}

async function liveOrSample<T>(
  live: () => Promise<T>,
  sample: () => T,
): Promise<T> {
  if (dataMode === "sample") return sample();
  try {
    const value = await live();
    dataMode = "live";
    return value;
  } catch (err) {
    if (dataMode === "live" || err instanceof ApiError) throw err;
    dataMode = "sample";
    return sample();
  }
}

export async function fetchWorkspace(): Promise<WorkspaceInfo> {
  return liveOrSample(
    async () => readJson(await fetch("/api/v1/workspace")),
    sampleWorkspace,
  );
}

export async function fetchValidation(): Promise<ValidationReport> {
  return liveOrSample(
    async () => readJson(await fetch("/api/v1/validate")),
    sampleValidation,
  );
}

export async function fetchBranches(): Promise<BranchInfo[]> {
  return liveOrSample(
    async () => readJson(await fetch("/api/v1/branches")),
    sampleBranches,
  );
}

export async function switchBranch(name: string): Promise<void> {
  await liveOrSample(
    async () => {
      const res = await fetch("/api/v1/branches/current", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ name }),
      });
      await readJson(res);
      return undefined;
    },
    () => {
      sampleSwitchBranch(name);
      return undefined;
    },
  );
  setStoredBranch(name);
}

export type ColumnContract = {
  table: string;
  missing_declared: string[];
  undeclared: string[];
};

export async function fetchSchemaCheck(branch?: string): Promise<ColumnContract[]> {
  const selected = branch || getStoredBranch() || "main";
  return liveOrSample(
    async () =>
      readJson(
        await fetch(`/api/v1/schema-check?branch=${encodeURIComponent(selected)}`, {
          headers: branchHeaders(selected),
        }),
      ),
    () => [],
  );
}

export async function registerFile(
  table: string,
  path: string,
  branch?: string,
): Promise<void> {
  const selected = branch || getStoredBranch() || "main";
  await liveOrSample(
    async () => {
      await readJson(
        await fetch("/api/v1/ingest", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ table, path, branch: selected }),
        }),
      );
      return undefined;
    },
    () => {
      throw new Error("Register a file from a running Broadsword workspace. The sample portal has no files to load.");
    },
  );
}

export async function createBranch(name: string, from: string): Promise<BranchInfo> {
  return liveOrSample(
    async () =>
      readJson(
        await fetch("/api/v1/branches", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ name, from }),
        }),
      ),
    () => sampleCreateBranch(name, from),
  );
}

export async function fetchCatalogTree(branch?: string): Promise<CatalogTree> {
  const selected = branch || getStoredBranch() || "main";
  return liveOrSample(
    async () => {
      const q = `?branch=${encodeURIComponent(selected)}`;
      return readJson(
        await fetch(`/api/v1/catalog/tree${q}`, {
          headers: branchHeaders(selected),
        }),
      );
    },
    () => sampleCatalogTree(selected),
  );
}

export async function fetchBranchDiff(branch: string): Promise<BranchDiffEntry[]> {
  return liveOrSample(
    async () =>
      readJson(
        await fetch(
          `/api/v1/branches/${encodeURIComponent(branch)}/diff?branch=main`,
        ),
      ),
    () => sampleDiff(branch),
  );
}

export type RowDiff = {
  namespace: string;
  table: string;
  added_count: number;
  removed_count: number;
  added: unknown[][];
  removed: unknown[][];
  truncated: boolean;
};

export type Governance = {
  mcp: { http: string; stdio: string; protocol: string };
  guards: {
    agent_can_write_main: boolean;
    agent_masks_pii: boolean;
    pii_columns: string[];
    timeout_secs: number;
    max_bytes_scanned: number;
  };
  routing: {
    small_query_max_bytes: number;
    external_engine: string | null;
    local_engine: string;
  };
  auth: {
    mode: string;
    issuer: string | null;
    audience: string | null;
    configured_tokens: number;
    hmac?: boolean;
  };
  autopilot?: { enabled: boolean; interval_secs: number };
  policies?: number;
  catalog_sync?: string[];
  pipelines: { name: string; branch: string; steps: string[] }[];
};

export async function fetchGovernance(): Promise<Governance> {
  return liveOrSample(
    async () => readJson(await fetch("/api/v1/governance")),
    () => sampleGovernance(),
  );
}

export async function mergeBranch(name: string, into = "main"): Promise<string[]> {
  return liveOrSample(
    async () => {
      const body = await readJson<{ updated_tables: string[] }>(
        await fetch(`/api/v1/branches/${encodeURIComponent(name)}/merge`, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ into }),
        }),
      );
      return body.updated_tables ?? [];
    },
    () => {
      throw new Error("Merge runs on a live workspace. Agents cannot merge.");
    },
  );
}

export type ContextChange = {
  kind: string;
  subject: string;
  name: string;
  detail: string;
};

export type ContextDiff = {
  branch: string;
  recorded: boolean;
  changes: ContextChange[];
};

export async function fetchContextDiff(branch: string): Promise<ContextDiff> {
  return liveOrSample(
    async () =>
      readJson(
        await fetch(`/api/v1/branches/${encodeURIComponent(branch)}/context-diff`),
      ),
    () => sampleContextDiff(branch),
  );
}

export async function fetchPrReport(branch: string): Promise<string> {
  return liveOrSample(
    async () => {
      const body = await readJson<{ markdown: string }>(
        await fetch(`/api/v1/branches/${encodeURIComponent(branch)}/pr-report`),
      );
      return body.markdown;
    },
    () => samplePrReport(branch),
  );
}

export async function fetchDataDiff(branch: string, table: string): Promise<RowDiff> {
  return liveOrSample(
    async () =>
      readJson(
        await fetch(
          `/api/v1/branches/${encodeURIComponent(branch)}/data-diff?table=${encodeURIComponent(table)}`,
        ),
      ),
    () => sampleDataDiff(branch, table),
  );
}

export async function runPipeline(name: string): Promise<string> {
  return liveOrSample(
    async () => {
      const body = await readJson<unknown>(
        await fetch(`/api/v1/pipelines/${encodeURIComponent(name)}/run`, { method: "POST" }),
      );
      const text = (body as { result?: { content?: { text?: string }[] } }).result?.content?.[0]
        ?.text;
      return text || JSON.stringify(body, null, 2);
    },
    () => `sample pipeline ${name} completed`,
  );
}

function sampleGovernance(): Governance {
  return {
    mcp: { http: "/mcp", stdio: "broadsword mcp", protocol: "2024-11-05" },
    guards: {
      agent_can_write_main: false,
      agent_masks_pii: true,
      pii_columns: ["email"],
      timeout_secs: 60,
      max_bytes_scanned: 53687091200,
    },
    routing: {
      small_query_max_bytes: 53687091200,
      external_engine: null,
      local_engine: "duckdb",
    },
    auth: { mode: "local", issuer: null, audience: null, configured_tokens: 0, hmac: false },
    autopilot: { enabled: true, interval_secs: 300 },
    policies: 0,
    catalog_sync: ["openmetadata", "datahub", "unity"],
    pipelines: [{ name: "count_events", branch: "main", steps: ["count"] }],
  };
}

function sampleDataDiff(branch: string, table: string): RowDiff {
  const [namespace, name] = table.includes(".")
    ? (table.split(".", 2) as [string, string])
    : ["analytics", table];
  if (branch !== "main" && name === "mrr") {
    return {
      namespace,
      table: name,
      added_count: 1,
      removed_count: 0,
      added: [[1, "42.0"]],
      removed: [],
      truncated: false,
    };
  }
  return {
    namespace,
    table: name,
    added_count: 0,
    removed_count: 0,
    added: [],
    removed: [],
    truncated: false,
  };
}

export async function runSql(sql: string, branch?: string): Promise<SqlResponse> {
  const selected = branch || getStoredBranch() || "main";
  return liveOrSample(
    async () =>
      readJson(
        await fetch("/api/v1/sql", {
          method: "POST",
          headers: {
            "Content-Type": "application/json",
            ...branchHeaders(selected),
          },
          body: JSON.stringify({ sql, branch: selected }),
        }),
      ),
    () => sampleSql(sql, selected),
  );
}
