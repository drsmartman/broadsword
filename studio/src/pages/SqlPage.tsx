import { useEffect, useState } from "react";
import Editor from "@monaco-editor/react";
import { fetchCatalogTree, runSql, type CatalogTree, type SqlResponse } from "../api";

const STARTER = "SELECT * FROM analytics.example_events";

export default function SqlPage({ branch }: { branch: string }) {
  const [sql, setSql] = useState(STARTER);
  const [result, setResult] = useState<SqlResponse | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [running, setRunning] = useState(false);
  const [tree, setTree] = useState<CatalogTree | null>(null);

  useEffect(() => {
    fetchCatalogTree(branch)
      .then(setTree)
      .catch(() => setTree(null));
  }, [branch]);

  async function onRun() {
    setRunning(true);
    setError(null);
    try {
      setResult(await runSql(sql, branch));
    } catch (err) {
      setResult(null);
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setRunning(false);
    }
  }

  return (
    <div className="space-y-4">
      <div>
        <h1 className="text-2xl font-semibold text-white">SQL workbench</h1>
        <p className="text-sm text-slate-400">
          Runs on branch <code className="text-sky-300">{branch}</code>
        </p>
      </div>
      {tree ? (
        <div className="flex flex-wrap gap-2 text-xs text-slate-300">
          {tree.namespaces.flatMap((namespace) =>
            namespace.tables.map((table) => (
              <button
                key={`${namespace.name}.${table.name}`}
                type="button"
                className="rounded-full border border-slate-700 px-2 py-1"
                onClick={() =>
                  setSql(`SELECT * FROM ${namespace.name}.${table.name}`)
                }
              >
                {namespace.name}.{table.name}
              </button>
            )),
          )}
        </div>
      ) : null}
      <div className="overflow-hidden rounded-xl border border-slate-700">
        <Editor
          height="180px"
          defaultLanguage="sql"
          theme="vs-dark"
          value={sql}
          onChange={(value) => setSql(value ?? "")}
          options={{ minimap: { enabled: false }, fontSize: 14, scrollBeyondLastLine: false }}
        />
      </div>
      <button
        type="button"
        data-tour="sql-run"
        className="rounded-md bg-sky-500 px-4 py-2 text-sm font-medium text-slate-950 disabled:opacity-60"
        onClick={onRun}
        disabled={running || sql.trim() === ""}
      >
        {running ? "Running…" : "Run"}
      </button>
      {error ? (
        <div className="rounded-xl border border-rose-500/40 bg-rose-500/10 p-4 text-sm text-rose-100">
          {error}
        </div>
      ) : null}
      {result ? <ResultTable result={result} /> : null}
    </div>
  );
}

function ResultTable({ result }: { result: SqlResponse }) {
  return (
    <section className="overflow-hidden rounded-xl border border-slate-800 bg-slate-900/60">
      <div className="border-b border-slate-800 px-4 py-2 text-sm text-slate-300">
        {result.row_count} row{result.row_count === 1 ? "" : "s"} on {result.branch}
        {result.committed_tables?.length
          ? ` · wrote ${result.committed_tables.join(", ")}`
          : ""}
      </div>
      <div className="overflow-auto">
        <table className="min-w-full text-left text-sm">
          <thead className="text-xs uppercase tracking-wide text-slate-500">
            <tr>
              {result.columns.map((column) => (
                <th key={column} className="px-4 py-2 font-medium">
                  {column}
                </th>
              ))}
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-800">
            {result.rows.length === 0 ? (
              <tr>
                <td className="px-4 py-3 text-slate-500" colSpan={result.columns.length || 1}>
                  No rows
                </td>
              </tr>
            ) : (
              result.rows.map((row, index) => (
                <tr key={index}>
                  {row.map((cell, cellIndex) => (
                    <td key={cellIndex} className="px-4 py-2 text-slate-100">
                      {formatCell(cell)}
                    </td>
                  ))}
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </section>
  );
}

function formatCell(cell: unknown): string {
  if (cell === null || cell === undefined) return "—";
  if (typeof cell === "number" || typeof cell === "boolean") return String(cell);
  if (typeof cell === "string") return formatDecimalDebug(cell);
  return JSON.stringify(cell);
}

function formatDecimalDebug(value: string): string {
  const match = value.match(
    /^Decimal\(Decimal \{ width: \d+, scale: (\d+), value: (-?\d+) \}\)$/,
  );
  if (!match) return value;
  const scale = Number(match[1]);
  const negative = match[2].startsWith("-");
  const digits = negative ? match[2].slice(1) : match[2];
  if (scale === 0) return `${negative ? "-" : ""}${digits}`;
  const padded = digits.padStart(scale + 1, "0");
  const point = padded.length - scale;
  return `${negative ? "-" : ""}${padded.slice(0, point)}.${padded.slice(point)}`;
}
