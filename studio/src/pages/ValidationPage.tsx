import { useEffect, useState } from "react";
import { fetchValidation, type ValidationReport } from "../api";

export default function ValidationPage() {
  const [report, setReport] = useState<ValidationReport | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    fetchValidation()
      .then(setReport)
      .catch((err: Error) => setError(err.message));
  }, []);

  if (error) {
    return (
      <div className="rounded-xl border border-rose-500/40 bg-rose-500/10 p-4 text-rose-100">
        {error}
      </div>
    );
  }

  if (!report) {
    return <p className="text-slate-400">Running validation…</p>;
  }

  return (
    <div className="space-y-4">
      <h1 className="text-2xl font-semibold text-white">Validation</h1>
      <div
        className={[
          "rounded-xl border p-4",
          report.ok
            ? "border-emerald-500/40 bg-emerald-500/10 text-emerald-100"
            : "border-rose-500/40 bg-rose-500/10 text-rose-100",
        ].join(" ")}
      >
        {report.ok
          ? "Manifests are valid, and described tables match their columns."
          : report.project_ok && report.context_ok
            ? "Manifests are valid. Column contract has mismatches."
            : "Validation failed. See issues below."}
      </div>
      <div className="grid gap-3 sm:grid-cols-2">
        <StatusChip label="project.yaml" ok={report.project_ok} />
        <StatusChip label="context.yaml" ok={report.context_ok} />
      </div>
      {report.issues.length > 0 && (
        <ul className="space-y-2">
          {report.issues.map((issue) => (
            <li
              key={`${issue.path}:${issue.message}`}
              className="rounded-lg border border-slate-800 bg-slate-900/60 p-3 text-sm"
            >
              <div className="font-medium text-amber-200">{issue.path}</div>
              <div className="text-slate-300">{issue.message}</div>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

function StatusChip({ label, ok }: { label: string; ok: boolean }) {
  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-4">
      <div className="text-xs uppercase tracking-wide text-slate-500">{label}</div>
      <div className={ok ? "text-emerald-300" : "text-rose-300"}>
        {ok ? "valid" : "invalid"}
      </div>
    </div>
  );
}
