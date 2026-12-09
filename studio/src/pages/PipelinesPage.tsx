import { useEffect, useState } from "react";
import { fetchGovernance, runPipeline, type Governance } from "../api";

export default function PipelinesPage() {
  const [info, setInfo] = useState<Governance | null>(null);
  const [output, setOutput] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [running, setRunning] = useState<string | null>(null);

  useEffect(() => {
    fetchGovernance()
      .then(setInfo)
      .catch((err: Error) => setError(err.message));
  }, []);

  if (!info && !error) return <p className="text-slate-400">Loading pipelines…</p>;

  return (
    <div className="space-y-4">
      <h1 className="text-2xl font-semibold text-white">Pipelines</h1>
      {error ? (
        <div className="rounded-xl border border-rose-500/40 bg-rose-500/10 p-4 text-rose-100">
          {error}
        </div>
      ) : null}
      <ul className="space-y-3">
        {(info?.pipelines ?? []).map((pipeline) => (
          <li
            key={pipeline.name}
            className="rounded-xl border border-slate-800 bg-slate-900/60 p-4"
          >
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div>
                <div className="font-medium text-slate-100">{pipeline.name}</div>
                <div className="text-xs text-slate-500">
                  branch {pipeline.branch} · {pipeline.steps.join(", ")}
                </div>
              </div>
              <button
                type="button"
                className="rounded-md bg-sky-500 px-3 py-1.5 text-sm font-medium text-slate-950 disabled:opacity-60"
                disabled={running === pipeline.name}
                onClick={async () => {
                  setRunning(pipeline.name);
                  setError(null);
                  try {
                    setOutput(await runPipeline(pipeline.name));
                  } catch (err) {
                    setError(err instanceof Error ? err.message : String(err));
                  } finally {
                    setRunning(null);
                  }
                }}
              >
                {running === pipeline.name ? "Running…" : "Run"}
              </button>
            </div>
          </li>
        ))}
      </ul>
      {output ? (
        <pre className="overflow-auto rounded-xl border border-slate-800 bg-slate-950 p-4 text-xs text-slate-200">
          {output}
        </pre>
      ) : null}
    </div>
  );
}
