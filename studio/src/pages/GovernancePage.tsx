import { useEffect, useState } from "react";
import { fetchGovernance, type Governance } from "../api";

export default function GovernancePage() {
  const [info, setInfo] = useState<Governance | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    fetchGovernance()
      .then(setInfo)
      .catch((err: Error) => setError(err.message));
  }, []);

  if (error) {
    return (
      <div className="rounded-xl border border-rose-500/40 bg-rose-500/10 p-4 text-rose-100">
        {error}
      </div>
    );
  }
  if (!info) return <p className="text-slate-400">Loading governance…</p>;

  return (
    <div className="space-y-4">
      <div>
        <h1 className="text-2xl font-semibold text-white" data-tour="governance-heading">
          Governance
        </h1>
        <p className="text-sm text-slate-400">
          MCP {info.mcp.protocol} at <code className="text-sky-300">{info.mcp.http}</code> and{" "}
          <code className="text-sky-300">{info.mcp.stdio}</code>
        </p>
      </div>
      <div className="grid gap-3 sm:grid-cols-2">
        <Card title="Agent writes to main" value={info.guards.agent_can_write_main ? "allowed" : "blocked"} />
        <Card title="Agent PII masking" value={info.guards.agent_masks_pii ? "on" : "off"} />
        <Card title="PII columns" value={info.guards.pii_columns.join(", ") || "none"} />
        <Card title="Query timeout" value={`${info.guards.timeout_secs}s`} />
        <Card title="Max bytes scanned" value={String(info.guards.max_bytes_scanned)} />
        <Card title="Local engine" value={info.routing.local_engine} />
        <Card title="External engine" value={info.routing.external_engine || "not configured"} />
        <Card title="Auth" value={info.auth.mode} />
        <Card
          title="Autopilot"
          value={
            info.autopilot?.enabled
              ? `every ${info.autopilot.interval_secs}s`
              : "off"
          }
        />
        <Card title="Policies" value={String(info.policies ?? 0)} />
        <Card title="Catalog sync" value={(info.catalog_sync ?? []).join(", ") || "none"} />
      </div>
    </div>
  );
}

function Card({ title, value }: { title: string; value: string }) {
  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-4">
      <div className="text-xs uppercase tracking-wide text-slate-500">{title}</div>
      <div className="mt-1 text-slate-100">{value}</div>
    </div>
  );
}
