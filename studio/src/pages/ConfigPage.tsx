import type { WorkspaceInfo } from "../api";

export default function ConfigPage({
  workspace,
}: {
  workspace: WorkspaceInfo | null;
}) {
  if (!workspace) {
    return <p className="text-slate-400">Loading config…</p>;
  }

  return (
    <div className="space-y-6">
      <h1 className="text-2xl font-semibold text-white">Config</h1>
      <YamlBlock title="project.yaml" body={workspace.project_yaml} />
      <YamlBlock title="context.yaml" body={workspace.context_yaml} />
    </div>
  );
}

function YamlBlock({ title, body }: { title: string; body: string }) {
  return (
    <section className="overflow-hidden rounded-xl border border-slate-800 bg-slate-900/60">
      <div className="border-b border-slate-800 px-4 py-2 text-sm font-medium text-slate-300">
        {title}
      </div>
      <pre className="max-h-[28rem] overflow-auto p-4 text-xs leading-relaxed text-sky-100/90">
        {body || "(empty)"}
      </pre>
    </section>
  );
}
