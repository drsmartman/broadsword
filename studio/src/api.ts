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

const BRANCH_KEY = "broadsword.branch";

export function getStoredBranch(): string | null {
  return localStorage.getItem(BRANCH_KEY);
}

export function setStoredBranch(branch: string) {
  localStorage.setItem(BRANCH_KEY, branch);
}

function branchHeaders(branch?: string): HeadersInit {
  const b = branch || getStoredBranch();
  return b ? { "X-Broadsword-Branch": b } : {};
}

export async function fetchWorkspace(): Promise<WorkspaceInfo> {
  const res = await fetch("/api/v1/workspace");
  if (!res.ok) throw new Error(`workspace API failed: ${res.status}`);
  return res.json();
}

export async function fetchValidation(): Promise<ValidationReport> {
  const res = await fetch("/api/v1/validate");
  if (!res.ok) throw new Error(`validate API failed: ${res.status}`);
  return res.json();
}

export async function fetchBranches(): Promise<BranchInfo[]> {
  const res = await fetch("/api/v1/branches");
  if (!res.ok) throw new Error(`branches API failed: ${res.status}`);
  return res.json();
}

export async function switchBranch(name: string): Promise<void> {
  const res = await fetch("/api/v1/branches/current", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ name }),
  });
  if (!res.ok) throw new Error(`switch branch failed: ${res.status}`);
  setStoredBranch(name);
}

export async function fetchCatalogTree(branch?: string): Promise<CatalogTree> {
  const q = branch ? `?branch=${encodeURIComponent(branch)}` : "";
  const res = await fetch(`/api/v1/catalog/tree${q}`, {
    headers: branchHeaders(branch),
  });
  if (!res.ok) throw new Error(`catalog tree failed: ${res.status}`);
  return res.json();
}
