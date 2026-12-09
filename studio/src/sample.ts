import type {
  BranchDiffEntry,
  BranchInfo,
  CatalogTree,
  ContextDiff,
  SqlResponse,
  ValidationReport,
  WorkspaceInfo,
} from "./api";

const exampleEvents = {
  namespace: "analytics",
  name: "example_events",
  snapshot_id: 1,
  schema: [
    { name: "event_id", type: "BIGINT" },
    { name: "email", type: "VARCHAR" },
  ],
  files: [] as string[],
};

const mrr = {
  namespace: "analytics",
  name: "mrr",
  snapshot_id: 2,
  schema: [
    { name: "customer_id", type: "INTEGER" },
    { name: "mrr", type: "DECIMAL" },
  ],
  files: ["data/analytics/mrr/part-000.parquet"],
};

const workspace: WorkspaceInfo = {
  name: "broadsword-demo",
  root: "/tmp/broadsword-demo",
  project_schema_version: 1,
  context_schema_version: 1,
  storage_kinds: ["local"],
  healthy: true,
  current_branch: "main",
  project_yaml: `# Broadsword workspace manifest
schema_version: 1
name: broadsword-demo

storage:
  - kind: local
    name: lake
    path: ./data

databases: []

compute:
  max_bytes_scanned: 53687091200
  query_timeout_secs: 60

roles:
  - name: agent
    can_write_main: false
    mask_pii: true
  - name: engineer
    can_write_main: true
    mask_pii: false
`,
  context_yaml: `# Broadsword semantic / AI context
schema_version: 1

domains:
  - name: analytics
    description: Default domain for broadsword-demo

tables:
  - name: analytics.example_events
    description: Placeholder example table
    columns:
      - name: event_id
        description: Unique event identifier
        pii: false
      - name: email
        description: User email
        pii: true

metrics:
  - name: event_count
    formula: count(*)
    description: Total events
`,
};

const validation: ValidationReport = {
  ok: true,
  project_ok: true,
  context_ok: true,
  issues: [],
};

let branches: BranchInfo[] = [
  {
    name: "main",
    parent: null,
    created_at: "2026-12-09T05:26:57Z",
    is_current: true,
    recorded: true,
    local: true,
  },
  {
    name: "feat/mrr",
    parent: "main",
    created_at: "2026-12-09T05:27:16Z",
    is_current: false,
    recorded: true,
    local: true,
  },
];

function currentBranch(): string {
  return branches.find((b) => b.is_current)?.name ?? "main";
}

export function sampleWorkspace(): WorkspaceInfo {
  return { ...workspace, current_branch: currentBranch() };
}

export function sampleValidation(): ValidationReport {
  return validation;
}

export function sampleBranches(): BranchInfo[] {
  return branches.map((b) => ({ ...b }));
}

export function sampleSwitchBranch(name: string): void {
  if (!branches.some((b) => b.name === name)) {
    throw new Error(`branch '${name}' not found`);
  }
  branches = branches.map((b) => ({ ...b, is_current: b.name === name }));
}

export function sampleCreateBranch(name: string, from: string): BranchInfo {
  const trimmed = name.trim();
  if (!trimmed) throw new Error("branch name required");
  if (trimmed === "main") throw new Error("cannot recreate main");
  if (branches.some((b) => b.name === trimmed)) {
    throw new Error(`branch '${trimmed}' already exists`);
  }
  if (!branches.some((b) => b.name === from)) {
    throw new Error(`branch '${from}' not found`);
  }
  const created: BranchInfo = {
    name: trimmed,
    parent: from,
    created_at: new Date().toISOString(),
    is_current: false,
    recorded: true,
    local: true,
  };
  branches = [...branches, created];
  return created;
}

export function sampleCatalogTree(branch: string): CatalogTree {
  const tables = branch === "main" ? [exampleEvents] : [exampleEvents, mrr];
  return {
    branch,
    namespaces: [{ name: "analytics", tables }],
  };
}

export function sampleDiff(branch: string): BranchDiffEntry[] {
  return [
    {
      namespace: "analytics",
      table: "example_events",
      base_snapshot: 1,
      branch_snapshot: 1,
      main_snapshot: 1,
      status: "unchanged",
    },
    ...(branch === "main"
      ? []
      : [
          {
            namespace: "analytics",
            table: "mrr",
            base_snapshot: null,
            branch_snapshot: 2,
            main_snapshot: null,
            status: "advanced",
          },
        ]),
  ];
}

export function sampleContextDiff(branch: string): ContextDiff {
  if (branch === "main") {
    return { branch, recorded: false, changes: [] };
  }
  return {
    branch,
    recorded: true,
    changes: [
      {
        kind: "changed",
        subject: "pii",
        name: "analytics.example_events.email",
        detail: "false → true",
      },
      {
        kind: "added",
        subject: "metric",
        name: "revenue",
        detail: "sum(mrr)",
      },
    ],
  };
}

export function samplePrReport(branch: string): string {
  return `# Data PR \`${branch}\` against \`main\`\n\n| Table | Status | Branch snapshot | Base snapshot |\n| --- | --- | --- | --- |\n| analytics.mrr | advanced | 2 | — |\n\n\`analytics.mrr\` row delta: +1 / -0\n`;
}

export function sampleSql(sql: string, branch: string): SqlResponse {
  const compact = sql.replace(/\s+/g, " ").trim().toLowerCase();
  if (compact.includes("analytics.mrr") || compact.endsWith("from mrr")) {
    if (branch === "main") {
      throw new Error("Catalog error: table analytics.mrr not found on main");
    }
    return {
      branch,
      columns: ["customer_id", "mrr"],
      rows: [[1, "42.0"]],
      row_count: 1,
    };
  }
  if (
    compact.includes("analytics.example_events") ||
    compact.includes("from example_events")
  ) {
    return {
      branch,
      columns: ["event_id", "email"],
      rows: [
        [1, "ada@example.com"],
        [2, "grace@example.com"],
      ],
      row_count: 2,
    };
  }
  throw new Error(
    "Sample workspace can run SELECT * FROM analytics.example_events and SELECT * FROM analytics.mrr. Connect a Broadsword control plane for other SQL.",
  );
}
