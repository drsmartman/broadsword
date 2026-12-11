import { useEffect, useState } from "react";
import {
  fetchBranchDiff,
  fetchContextDiff,
  fetchDataDiff,
  fetchPrReport,
  mergeBranch,
  type BranchDiffEntry,
  type ContextDiff,
  type RowDiff,
} from "../api";

export default function DiffPage({ branch }: { branch: string }) {
  const [rows, setRows] = useState<BranchDiffEntry[] | null>(null);
  const [rowDiff, setRowDiff] = useState<RowDiff | null>(null);
  const [definition, setDefinition] = useState<ContextDiff | null>(null);
  const [report, setReport] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [merging, setMerging] = useState(false);
  const [merged, setMerged] = useState<string[] | null>(null);
  const [reload, setReload] = useState(0);

  useEffect(() => {
    setRows(null);
    setRowDiff(null);
    setDefinition(null);
    setReport(null);
    setError(null);
    fetchBranchDiff(branch)
      .then(async (entries) => {
        setRows(entries);
        if (branch === "main") return;
        const changed = entries.find((entry) => entry.status !== "unchanged");
        const jobs: Promise<void>[] = [
          fetchContextDiff(branch).then(setDefinition),
          fetchPrReport(branch).then(setReport),
        ];
        if (changed) {
          jobs.push(
            fetchDataDiff(branch, `${changed.namespace}.${changed.table}`).then(setRowDiff),
          );
        }
        await Promise.all(jobs);
      })
      .catch((err: Error) => setError(err.message));
  }, [branch, reload]);

  return (
    <div className="space-y-4">
      <div>
        <h1 className="text-2xl font-semibold text-white" data-tour="diff-heading">
          Data diff
        </h1>
        <p className="text-sm text-slate-400">
          <code className="text-sky-300">{branch}</code> compared with{" "}
          <code className="text-sky-300">main</code>. Definition changes sit beside the row delta.
        </p>
        <p className="text-sm text-slate-300">Only a person can merge. Agents cannot.</p>
      </div>
      {branch === "main" ? (
        <p className="text-sm text-slate-400">
          Switch to a feature branch to see tables that moved ahead of main.
        </p>
      ) : null}
      {error ? (
        <div className="rounded-xl border border-rose-500/40 bg-rose-500/10 p-4 text-rose-100">
          {error}
        </div>
      ) : null}
      {!rows && !error ? <p className="text-slate-400">Comparing snapshots…</p> : null}
      {rows ? (
        <div className="overflow-hidden rounded-xl border border-slate-800 bg-slate-900/60">
          <table className="min-w-full text-left text-sm">
            <thead className="text-xs uppercase tracking-wide text-slate-500">
              <tr>
                <th className="px-4 py-2 font-medium">Table</th>
                <th className="px-4 py-2 font-medium">Status</th>
                <th className="px-4 py-2 font-medium">Branch snapshot</th>
                <th className="px-4 py-2 font-medium">Main snapshot</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-800">
              {rows.length === 0 ? (
                <tr>
                  <td className="px-4 py-3 text-slate-500" colSpan={4}>
                    No tables to compare
                  </td>
                </tr>
              ) : (
                rows.map((row) => (
                  <tr key={`${row.namespace}.${row.table}`}>
                    <td className="px-4 py-3 text-slate-100">
                      {row.namespace}.{row.table}
                    </td>
                    <td className="px-4 py-3">
                      <Status status={row.status} />
                    </td>
                    <td className="px-4 py-3 text-slate-300">{row.branch_snapshot ?? "—"}</td>
                    <td className="px-4 py-3 text-slate-300">{row.main_snapshot ?? "—"}</td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      ) : null}
      {branch !== "main" ? (
        <div className={`grid gap-4 ${rowDiff ? "lg:grid-cols-2" : ""}`}>
          {rowDiff ? (
            <section className="space-y-2 rounded-xl border border-slate-800 bg-slate-900/60 p-4">
              <h2 className="text-sm font-medium text-slate-200">
                Row delta {rowDiff.namespace}.{rowDiff.table}
              </h2>
              <p className="text-sm text-slate-400">
                +{rowDiff.added_count} added, −{rowDiff.removed_count} removed
                {rowDiff.truncated ? " (preview truncated)" : ""}
              </p>
              <RowList title="Added" rows={rowDiff.added} />
              <RowList title="Removed" rows={rowDiff.removed} />
            </section>
          ) : null}
          <section className="space-y-2 rounded-xl border border-slate-800 bg-slate-900/60 p-4">
            <h2 className="text-sm font-medium text-slate-200">Definition changes</h2>
            <p className="text-sm text-slate-400">
              context.yaml compared with the copy saved when this branch was created.
            </p>
            {definition && !definition.recorded ? (
              <p className="text-sm text-slate-400">
                No context.yaml snapshot was saved for this branch.
              </p>
            ) : null}
            {definition?.recorded && definition.changes.length === 0 ? (
              <p className="text-sm text-slate-400">
                No changes in tables, columns, PII flags, metrics, or verified queries.
              </p>
            ) : null}
            {definition && definition.changes.length > 0 ? (
              <ul className="space-y-1 text-sm text-slate-200">
                {definition.changes.map((change) => (
                  <li key={`${change.kind}-${change.subject}-${change.name}`}>
                    <span className={changeTone(change.kind)}>{change.kind}</span> {change.subject}{" "}
                    <code className="text-sky-300">{change.name}</code>
                    {change.detail ? <span className="text-slate-400"> — {change.detail}</span> : null}
                  </li>
                ))}
              </ul>
            ) : null}
          </section>
        </div>
      ) : null}
      {report ? (
        <section className="space-y-2 rounded-xl border border-slate-800 bg-slate-900/60 p-4">
          <h2 className="text-sm font-medium text-slate-200">Data PR report</h2>
          <p className="text-sm text-slate-400">
            Computed from the catalog. The agent reads this same text and does not write the record.
          </p>
          <pre className="overflow-x-auto whitespace-pre-wrap font-mono text-xs text-slate-200">
            {report}
          </pre>
        </section>
      ) : null}
      {branch !== "main" ? (
        <section className="space-y-2 rounded-xl border border-slate-800 bg-slate-900/60 p-4">
          <button
            type="button"
            className="rounded-md bg-sky-500 px-3 py-2 text-sm font-medium text-slate-950 disabled:opacity-60"
            disabled={merging}
            onClick={async () => {
              setMerging(true);
              setError(null);
              try {
                const updated = await mergeBranch(branch, "main");
                setMerged(updated);
                setReload((value) => value + 1);
              } catch (err) {
                setError(err instanceof Error ? err.message : String(err));
              } finally {
                setMerging(false);
              }
            }}
          >
            {merging ? "Merging…" : `Merge ${branch} into main`}
          </button>
          {merged ? (
            <p className="text-sm text-emerald-300">
              {merged.length === 0
                ? "Merged into main. No tables changed."
                : `Merged into main: ${merged.join(", ")}`}
            </p>
          ) : null}
        </section>
      ) : null}
    </div>
  );
}

function RowList({ title, rows }: { title: string; rows: unknown[][] }) {
  if (rows.length === 0) return null;
  return (
    <div>
      <div className="mb-1 text-xs uppercase tracking-wide text-slate-500">{title}</div>
      <ul className="space-y-1 font-mono text-xs text-slate-200">
        {rows.map((row, index) => (
          <li key={index}>{JSON.stringify(row)}</li>
        ))}
      </ul>
    </div>
  );
}

function changeTone(kind: string) {
  if (kind === "added") return "text-emerald-300";
  if (kind === "removed") return "text-rose-300";
  return "text-amber-200";
}

function Status({ status }: { status: string }) {
  const tone =
    status === "advanced"
      ? "bg-sky-500/15 text-sky-200"
      : status === "conflict" || status === "diverged"
        ? "bg-rose-500/15 text-rose-200"
        : "bg-slate-800 text-slate-300";
  return (
    <span className={`rounded-full px-2 py-1 text-xs font-medium ${tone}`}>{status}</span>
  );
}
