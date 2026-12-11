import { useEffect, useRef, useState } from "react";

type Lens = "flow" | "health" | "bottlenecks" | "quality" | "transforms" | "access" | "volumes";
type Health = "healthy" | "watch" | "blocked";

type MonitorNode = {
  id: string;
  name: string;
  kind: string;
  health: Health;
  x: number;
  y: number;
  volume: string;
  quality: string;
  transform: string;
  access: string;
  bottleneck?: string;
  lenses: Lens[];
};

const lenses: { id: Lens; label: string }[] = [
  { id: "flow", label: "Flow" },
  { id: "health", label: "Health" },
  { id: "bottlenecks", label: "Bottlenecks" },
  { id: "quality", label: "Quality" },
  { id: "transforms", label: "Transforms" },
  { id: "access", label: "Access" },
  { id: "volumes", label: "Volumes" },
];

const nodes: MonitorNode[] = [
  {
    id: "files",
    name: "Local files",
    kind: "Connect",
    health: "healthy",
    x: 14,
    y: 24,
    volume: "Seed files on disk",
    quality: "Path recorded with the load",
    transform: "Ingest into the branch",
    access: "Engineer role",
    lenses: ["flow", "health", "volumes", "transforms", "access"],
  },
  {
    id: "context",
    name: "context.yaml",
    kind: "Catalog",
    health: "healthy",
    x: 14,
    y: 76,
    volume: "1 described table",
    quality: "email tagged pii: true",
    transform: "Meaning stays in Git",
    access: "Agents read it over MCP",
    lenses: ["flow", "health", "quality", "access", "volumes"],
  },
  {
    id: "events",
    name: "example_events",
    kind: "analytics",
    health: "healthy",
    x: 38,
    y: 50,
    volume: "2 rows",
    quality: "Columns match context.yaml",
    transform: "Seeded by init",
    access: "Agent sees email masked",
    lenses: ["flow", "health", "quality", "volumes", "access", "transforms"],
  },
  {
    id: "pipeline",
    name: "count_events",
    kind: "Pipeline",
    health: "healthy",
    x: 60,
    y: 22,
    volume: "1 SQL step",
    quality: "Smoke query",
    transform: "count(*) as event_count",
    access: "Runs on the job branch",
    lenses: ["flow", "health", "transforms", "quality", "volumes"],
  },
  {
    id: "mrr",
    name: "mrr",
    kind: "feat/mrr",
    health: "watch",
    x: 60,
    y: 78,
    volume: "1 row ahead of main",
    quality: "Not merged",
    transform: "Branch-local table",
    access: "Feature branch only",
    bottleneck: "Still ahead of main. Diff it before you merge.",
    lenses: ["flow", "health", "bottlenecks", "volumes", "quality", "access"],
  },
  {
    id: "duckdb",
    name: "DuckDB",
    kind: "Compute",
    health: "healthy",
    x: 84,
    y: 20,
    volume: "Under the local limit",
    quality: "Branch-scoped results",
    transform: "SQL on the header branch",
    access: "Role from the session",
    lenses: ["flow", "health", "transforms", "access", "volumes"],
  },
  {
    id: "external",
    name: "External engine",
    kind: "Compute",
    health: "watch",
    x: 84,
    y: 80,
    volume: "No scans sent",
    quality: "Oversized scans refuse",
    transform: "Not connected",
    access: "Unused",
    bottleneck: "No external engine is connected. Scans past the local limit do not run.",
    lenses: ["health", "bottlenecks", "transforms", "volumes"],
  },
  {
    id: "agent",
    name: "Agent MCP",
    kind: "Agents",
    health: "blocked",
    x: 84,
    y: 50,
    volume: "Governed reads",
    quality: "PII mask on",
    transform: "No DDL on main",
    access: "Writes to main blocked",
    bottleneck: "By design. The agent role cannot write production.",
    lenses: ["flow", "health", "access", "quality", "bottlenecks"],
  },
];

const edges: { from: string; to: string; label: string }[] = [
  { from: "files", to: "events", label: "load" },
  { from: "context", to: "events", label: "describe" },
  { from: "events", to: "pipeline", label: "2 rows" },
  { from: "events", to: "mrr", label: "branch" },
  { from: "pipeline", to: "duckdb", label: "SQL" },
  { from: "duckdb", to: "agent", label: "masked" },
  { from: "mrr", to: "agent", label: "read" },
];

const healthTone: Record<Health, string> = {
  healthy: "border-emerald-500/50 text-emerald-300",
  watch: "border-amber-500/60 text-amber-200",
  blocked: "border-rose-500/60 text-rose-200",
};

function byId(id: string) {
  return nodes.find((node) => node.id === id)!;
}

export default function MonitorsDisplay() {
  const frame = useRef<HTMLDivElement>(null);
  const [lens, setLens] = useState<Lens>("flow");
  const [selected, setSelected] = useState<string>("events");
  const [expanded, setExpanded] = useState(false);

  useEffect(() => {
    function onChange() {
      setExpanded(document.fullscreenElement === frame.current);
    }
    document.addEventListener("fullscreenchange", onChange);
    return () => document.removeEventListener("fullscreenchange", onChange);
  }, []);

  async function toggleFullScreen() {
    const node = frame.current;
    if (!node) return;
    if (document.fullscreenElement === node) {
      await document.exitFullscreen();
      return;
    }
    try {
      await node.requestFullscreen();
    } catch {
      setExpanded((value) => !value);
    }
  }

  const focus = byId(selected);
  const watches = nodes.filter((node) => node.health !== "healthy").length;

  return (
    <div
      ref={frame}
      className={[
        "flex flex-col bg-slate-950 text-slate-100",
        expanded ? "fixed inset-0 z-50 h-screen p-4" : "min-h-[40rem] rounded-2xl border border-slate-800",
      ].join(" ")}
    >
      <div className="flex flex-wrap items-start justify-between gap-3 border-b border-slate-800 px-4 py-3">
        <div>
          <h1 className="text-xl font-semibold text-white">Monitors</h1>
          <p className="mt-1 text-sm text-slate-400">
            {nodes.filter((node) => node.health === "healthy").length} healthy, {watches} to look at.
            Demo catalog is 3 rows across two tables.
          </p>
        </div>
        <button
          type="button"
          className="rounded-md border border-slate-600 px-3 py-1.5 text-sm text-slate-100"
          onClick={toggleFullScreen}
        >
          {expanded ? "Exit full screen" : "Full screen"}
        </button>
      </div>

      <div className="flex flex-wrap gap-2 px-4 py-3">
        {lenses.map((item) => (
          <button
            key={item.id}
            type="button"
            className={[
              "rounded-full px-3 py-1 text-xs",
              lens === item.id
                ? "bg-sky-400 text-slate-950"
                : "border border-slate-700 text-slate-300",
            ].join(" ")}
            onClick={() => setLens(item.id)}
          >
            {item.label}
          </button>
        ))}
      </div>

      <div className="grid min-h-0 flex-1 gap-3 px-4 pb-4 lg:grid-cols-[1fr_18rem]">
        <div className="relative min-h-[36rem] overflow-hidden rounded-xl border border-slate-800 bg-[radial-gradient(circle_at_top,rgba(56,189,248,0.08),transparent_45%)]">
          <svg className="absolute inset-0 h-full w-full" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
            {edges.map((edge) => {
              const from = byId(edge.from);
              const to = byId(edge.to);
              const hot = lens === "flow" || lens === "volumes";
              return (
                <line
                  key={`${edge.from}-${edge.to}`}
                  x1={from.x}
                  y1={from.y}
                  x2={to.x}
                  y2={to.y}
                  stroke={hot ? "#7dd3fc" : "#334155"}
                  strokeWidth={hot ? 0.6 : 0.35}
                />
              );
            })}
            <line
              x1={byId("duckdb").x}
              y1={byId("duckdb").y}
              x2={byId("external").x}
              y2={byId("external").y}
              stroke="#fbbf24"
              strokeWidth="0.45"
              strokeDasharray="1.2 0.8"
            />
          </svg>
          {nodes.map((node) => {
            const lit = node.lenses.includes(lens) || node.id === selected;
            return (
              <button
                key={node.id}
                type="button"
                className={[
                  "absolute w-[7.25rem] -translate-x-1/2 -translate-y-1/2 rounded-xl border bg-slate-900/95 px-2 py-2 text-left shadow-lg transition sm:w-36 sm:px-3",
                  healthTone[node.health],
                  node.id === selected ? "ring-2 ring-sky-300" : "",
                  lit ? "opacity-100" : "opacity-35",
                ].join(" ")}
                style={{ left: `${node.x}%`, top: `${node.y}%` }}
                onClick={() => setSelected(node.id)}
              >
                <div className="text-[10px] uppercase tracking-wide text-slate-500">{node.kind}</div>
                <div className="truncate text-sm font-medium text-white">{node.name}</div>
                <div className="mt-1 truncate text-[11px] text-slate-400">
                  {lens === "volumes"
                    ? node.volume
                    : lens === "quality"
                      ? node.quality
                      : lens === "transforms"
                        ? node.transform
                        : lens === "access"
                          ? node.access
                          : lens === "bottlenecks"
                            ? node.bottleneck ?? "Clear"
                            : node.health}
                </div>
              </button>
            );
          })}
        </div>

        <aside className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
          <div className="text-[10px] uppercase tracking-[0.16em] text-slate-500">{focus.kind}</div>
          <h2 className="mt-1 text-lg font-semibold text-white">{focus.name}</h2>
          <p className={`mt-2 text-sm ${healthTone[focus.health].split(" ").at(-1)}`}>{focus.health}</p>
          <dl className="mt-4 space-y-3 text-sm">
            <Detail label="Volume" value={focus.volume} />
            <Detail label="Quality" value={focus.quality} />
            <Detail label="Transform" value={focus.transform} />
            <Detail label="Access" value={focus.access} />
            <Detail label="Bottleneck" value={focus.bottleneck ?? "None"} />
          </dl>
        </aside>
      </div>
    </div>
  );
}

function Detail({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <dt className="text-[10px] uppercase tracking-wide text-slate-500">{label}</dt>
      <dd className="mt-0.5 text-slate-200">{value}</dd>
    </div>
  );
}
