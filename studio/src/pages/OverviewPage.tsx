import type { WorkspaceInfo } from "../api";

export default function OverviewPage({
  workspace,
}: {
  workspace: WorkspaceInfo | null;
}) {
  if (!workspace) {
    return <p className="text-slate-400">Loading workspace…</p>;
  }

  return (
    <div className="space-y-4">
      <h1 className="text-2xl font-semibold text-white" data-tour="overview-heading">
        Workspace overview
      </h1>
      <div className="grid gap-4 sm:grid-cols-2">
        <Card title="Name" value={workspace.name} />
        <Card
          title="Storage backends"
          value={workspace.storage_kinds.join(", ") || "none"}
        />
        <Card
          title="project.yaml schema"
          value={String(workspace.project_schema_version ?? "—")}
        />
        <Card
          title="context.yaml schema"
          value={String(workspace.context_schema_version ?? "—")}
        />
      </div>
      <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-4 text-sm text-slate-300">
        <div className="mb-1 text-xs uppercase tracking-wide text-slate-500">
          Root
        </div>
        <code className="break-all">{workspace.root}</code>
      </div>
    </div>
  );
}

function Card({ title, value }: { title: string; value: string }) {
  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-4">
      <div className="mb-1 text-xs uppercase tracking-wide text-slate-500">
        {title}
      </div>
      <div className="text-lg font-medium text-slate-100">{value}</div>
    </div>
  );
}
