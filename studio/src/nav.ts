export type NavItem = {
  label: string;
  to: string;
  tour?: string;
};

export type NavGroup = {
  label: string;
  items: NavItem[];
};

export const studioNav: NavGroup[] = [
  {
    label: "Workspace",
    items: [
      { label: "Home", to: "/" },
      { label: "Overview", to: "/overview", tour: "nav-overview" },
      { label: "Converse", to: "/converse" },
    ],
  },
  {
    label: "Connect",
    items: [
      { label: "Files", to: "/explorer" },
      { label: "Databases", to: "/connect/databases" },
      { label: "Object storage", to: "/connect/storage" },
      { label: "Streams", to: "/connect/streams" },
      { label: "Documents", to: "/connect/documents" },
    ],
  },
  {
    label: "Catalog",
    items: [
      { label: "Explorer", to: "/explorer" },
      { label: "Context", to: "/catalog/context" },
      { label: "Lineage", to: "/catalog/lineage" },
      { label: "Search", to: "/catalog/search" },
    ],
  },
  {
    label: "Develop",
    items: [
      { label: "SQL", to: "/sql" },
      { label: "Notebooks", to: "/notebook" },
      { label: "Branches", to: "/explorer" },
    ],
  },
  {
    label: "Pipelines",
    items: [
      { label: "Jobs", to: "/pipelines" },
      { label: "Runs", to: "/pipelines/runs" },
      { label: "Schedules", to: "/pipelines/schedules" },
    ],
  },
  {
    label: "Quality",
    items: [
      { label: "Diff", to: "/diff" },
      { label: "Tests", to: "/quality/tests" },
      { label: "Data pull requests", to: "/diff" },
    ],
  },
  {
    label: "Agents",
    items: [
      { label: "MCP", to: "/governance" },
      { label: "Guardrails", to: "/governance" },
      { label: "Evaluations", to: "/agents/evaluations" },
    ],
  },
  {
    label: "Governance",
    items: [
      { label: "Roles", to: "/governance" },
      { label: "Masking", to: "/governance" },
      { label: "Policies", to: "/governance/policies" },
      { label: "Audit", to: "/governance/audit" },
    ],
  },
  {
    label: "Observe",
    items: [
      { label: "Monitors", to: "/observe" },
      { label: "Alerts", to: "/observe/alerts" },
      { label: "Data flow", to: "/observe/flow" },
    ],
  },
  {
    label: "Compute",
    items: [
      { label: "Engines", to: "/compute" },
      { label: "Routing", to: "/compute/routing" },
      { label: "Cost", to: "/compute/cost" },
    ],
  },
  {
    label: "Admin",
    items: [
      { label: "Config", to: "/config" },
      { label: "Validation", to: "/validation" },
      { label: "Members", to: "/admin/members" },
      { label: "Billing", to: "/admin/billing" },
      { label: "Guide", to: "/guide", tour: "nav-guide" },
    ],
  },
];

export type Surface = {
  title: string;
  lede: string;
  points: string[];
};

export const surfaces: Record<string, Surface> = {
  "/connect/databases": {
    title: "Databases",
    lede: "Live connections to Postgres and MySQL, queried beside Iceberg tables.",
    points: ["Connection from project.yaml", "Federated joins", "Credentials stay in env vars"],
  },
  "/connect/storage": {
    title: "Object storage",
    lede: "Local disk, MinIO, S3, GCS, and R2 as the lake behind the catalog.",
    points: ["One storage block in project.yaml", "No copy when you branch", "Readable by other Iceberg engines"],
  },
  "/connect/streams": {
    title: "Streams",
    lede: "Append-only event streams landing in branch-scoped tables.",
    points: ["Named stream sources", "Branch-local landing", "Backfill from a point in time"],
  },
  "/connect/documents": {
    title: "Documents",
    lede: "PDFs, notes, and transcripts refined into tables with the source path kept.",
    points: ["File ingest", "Source lineage", "Schema checked against context.yaml"],
  },
  "/catalog/context": {
    title: "Context",
    lede: "The business meaning in context.yaml: domains, metrics, joins, and PII tags.",
    points: ["Git-tracked definitions", "Used by SQL and agents", "Export to OpenMetadata, DataHub, and Unity"],
  },
  "/catalog/lineage": {
    title: "Lineage",
    lede: "Which pipelines, queries, and files produced a table on this branch.",
    points: ["Table to source", "Column tags carried through", "Visible to agents over MCP"],
  },
  "/catalog/search": {
    title: "Search",
    lede: "Find a table, metric, or verified query from the catalog and context.",
    points: ["Names and descriptions", "PII tags", "Verified SQL"],
  },
  "/pipelines/runs": {
    title: "Runs",
    lede: "Each pipeline execution, on the branch it was aimed at.",
    points: ["Start time and status", "SQL and runner output", "Tied to the job in project.yaml"],
  },
  "/pipelines/schedules": {
    title: "Schedules",
    lede: "When jobs run, including the autopilot window for maintenance.",
    points: ["Interval from project.yaml", "Branch target", "Idle compaction and snapshot expiry"],
  },
  "/quality/tests": {
    title: "Tests",
    lede: "Assertions a branch must pass before it merges to main.",
    points: ["Row counts and null checks", "Tied to context.yaml", "Shown on the data pull request"],
  },
  "/agents/evaluations": {
    title: "Evaluations",
    lede: "Checks that an agent stayed inside the branch, the mask, and the scan limit.",
    points: ["No writes to main", "PII stayed masked", "Query stopped at the byte limit"],
  },
  "/governance/policies": {
    title: "Policies",
    lede: "Policy-as-code for who can read a row or a column, on every surface.",
    points: ["Declared in project.yaml", "Same rule for SQL, notebooks, and MCP", "Agent role cannot widen it"],
  },
  "/governance/audit": {
    title: "Audit",
    lede: "Who queried, branched, or merged, and which role they used.",
    points: ["SQL and MCP calls", "Branch and role", "Kept with the workspace"],
  },
  "/compute/routing": {
    title: "Routing",
    lede: "Small scans stay on DuckDB. Larger ones go to the external engine you name.",
    points: ["Threshold in project.yaml", "Refuses to run until that engine is connected", "Same SQL either way"],
  },
  "/compute/cost": {
    title: "Cost",
    lede: "Bytes scanned and time spent, by branch and by role.",
    points: ["Query timeout", "Max bytes scanned", "Agent sessions counted apart from engineers"],
  },
  "/admin/members": {
    title: "Members",
    lede: "People and agent identities on this workspace.",
    points: ["Engineer and agent roles", "Who may write main", "Hosted workspaces share this list"],
  },
  "/admin/billing": {
    title: "Billing",
    lede: "Core is free. Cloud is a priced workspace. No card is collected yet.",
    points: ["$0 when you run it yourself", "$49 per hosted workspace each month", "Enterprise is custom"],
  },
};
