import { useEffect, useState } from "react";
import { createBranch, fetchCatalogTree, type CatalogTree } from "../api";

export default function ExplorerPage({
  branch,
  onCreated,
}: {
  branch: string;
  onCreated: (name: string) => void;
}) {
  const [tree, setTree] = useState<CatalogTree | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [name, setName] = useState("");
  const [creating, setCreating] = useState(false);

  useEffect(() => {
    setTree(null);
    fetchCatalogTree(branch)
      .then(setTree)
      .catch((err: Error) => setError(err.message));
  }, [branch]);

  return (
    <div className="space-y-4">
      <div>
        <h1 className="text-2xl font-semibold text-white">Lakehouse explorer</h1>
        <p className="text-sm text-slate-400">
          Branch <code className="text-sky-300">{tree?.branch ?? branch}</code>
        </p>
      </div>
      <form
        data-tour="create-branch"
        className="flex flex-wrap items-center gap-2"
        onSubmit={async (event) => {
          event.preventDefault();
          setCreating(true);
          setError(null);
          try {
            const created = await createBranch(name, branch);
            setName("");
            onCreated(created.name);
          } catch (err) {
            setError(err instanceof Error ? err.message : String(err));
          } finally {
            setCreating(false);
          }
        }}
      >
        <input
          className="rounded-md border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-100"
          placeholder="feat/name"
          aria-label="New branch name"
          value={name}
          onChange={(e) => setName(e.target.value)}
        />
        <button
          type="submit"
          className="rounded-md border border-slate-700 px-3 py-2 text-sm text-slate-100 disabled:opacity-60"
          disabled={creating || name.trim() === ""}
        >
          {creating ? "Creating…" : `Create from ${branch}`}
        </button>
      </form>
      {error ? (
        <div className="rounded-xl border border-rose-500/40 bg-rose-500/10 p-4 text-rose-100">
          {error}
        </div>
      ) : null}
      {!tree ? <p className="text-slate-400">Loading lakehouse…</p> : null}
      {tree && tree.namespaces.length === 0 ? (
        <p className="text-slate-400">No namespaces yet.</p>
      ) : null}
      {tree && tree.namespaces.length > 0 ? (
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
      ) : null}
    </div>
  );
}
