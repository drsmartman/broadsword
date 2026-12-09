import { useEffect, useState } from "react";
import { fetchCatalogTree, type CatalogTree } from "../api";

export default function ExplorerPage({ branch }: { branch: string }) {
  const [tree, setTree] = useState<CatalogTree | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setTree(null);
    fetchCatalogTree(branch)
      .then(setTree)
      .catch((err: Error) => setError(err.message));
  }, [branch]);

  if (error) {
    return (
      <div className="rounded-xl border border-rose-500/40 bg-rose-500/10 p-4 text-rose-100">
        {error}
      </div>
    );
  }

  if (!tree) {
    return <p className="text-slate-400">Loading lakehouse…</p>;
  }

  return (
    <div className="space-y-4">
      <div>
        <h1 className="text-2xl font-semibold text-white">Lakehouse explorer</h1>
        <p className="text-sm text-slate-400">
          Branch <code className="text-sky-300">{tree.branch}</code>
        </p>
      </div>
      {tree.namespaces.length === 0 ? (
        <p className="text-slate-400">No namespaces yet.</p>
      ) : (
        <div className="space-y-3">
          {tree.namespaces.map((ns) => (
            <section
              key={ns.name}
              className="rounded-xl border border-slate-800 bg-slate-900/60"
            >
              <div className="border-b border-slate-800 px-4 py-2 text-sm font-medium text-slate-200">
                {ns.name}
              </div>
              <ul className="divide-y divide-slate-800">
                {ns.tables.length === 0 ? (
                  <li className="px-4 py-3 text-sm text-slate-500">No tables</li>
                ) : (
                  ns.tables.map((t) => (
                    <li key={`${t.namespace}.${t.name}`} className="px-4 py-3">
                      <div className="flex items-center justify-between gap-3">
                        <div>
                          <div className="font-medium text-slate-100">{t.name}</div>
                          <div className="text-xs text-slate-500">
                            snapshot {t.snapshot_id ?? "—"} · {t.files.length} file(s) ·{" "}
                            {t.schema.map((c) => c.name).join(", ")}
                          </div>
                        </div>
                      </div>
                    </li>
                  ))
                )}
              </ul>
            </section>
          ))}
        </div>
      )}
    </div>
  );
}
