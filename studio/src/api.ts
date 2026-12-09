import {
  sampleBranches,
  sampleCatalogTree,
  sampleCreateBranch,
  sampleDiff,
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
