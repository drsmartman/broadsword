import MonitorsDisplay from "./MonitorsDisplay";

const flow = ["Connect", "Catalog", "Pipelines", "Quality", "Agents"];

const panels = [
  {
    title: "Monitors",
    body: "Freshness, row counts, and failed jobs on the current branch.",
  },
  {
    title: "Alerts",
    body: "A page when a test fails, a pipeline stops, or a scan hits its limit.",
  },
  {
    title: "Data flow",
    body: "How a file or query becomes a table, and which branch it landed on.",
  },
];

export default function ObservePage({ focus }: { focus?: string }) {
  if (!focus) return <MonitorsDisplay />;

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-semibold text-white">Observe</h1>
        <p className="mt-2 max-w-2xl text-sm leading-6 text-slate-400">
          Monitors, alerts, and the path data takes through this workspace.
          {focus ? ` This view is ${focus}.` : ""} Nothing is firing yet.
        </p>
      </div>
      <ol className="flex flex-wrap items-center gap-2 text-sm">
        {flow.map((step, index) => (
          <li key={step} className="flex items-center gap-2">
            <span className="rounded-full border border-slate-700 bg-slate-900 px-3 py-1 text-slate-200">
              {step}
            </span>
            {index < flow.length - 1 ? <span className="text-slate-600">→</span> : null}
          </li>
        ))}
      </ol>
      <div className="grid gap-3 md:grid-cols-3">
        {panels.map((panel) => (
          <article key={panel.title} className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
            <h2 className="font-medium text-white">{panel.title}</h2>
            <p className="mt-2 text-sm leading-6 text-slate-400">{panel.body}</p>
            <p className="mt-4 text-xs uppercase tracking-wide text-slate-500">No events</p>
          </article>
        ))}
      </div>
    </div>
  );
}
