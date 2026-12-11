export default function ComputePage() {
  return (
    <div className="space-y-4">
      <div>
        <h1 className="text-2xl font-semibold text-white">Engines</h1>
        <p className="mt-2 max-w-2xl text-sm leading-6 text-slate-400">
          DuckDB answers the laptop-sized scans. A named external engine takes
          the ones past the byte threshold, once it is connected.
        </p>
      </div>
      <div className="grid gap-3 sm:grid-cols-2">
        <article className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
          <h2 className="font-medium text-white">Local</h2>
          <p className="mt-2 text-sm text-slate-400">Embedded DuckDB, scoped to the branch in the header.</p>
        </article>
        <article className="rounded-xl border border-slate-800 bg-slate-900/70 p-4">
          <h2 className="font-medium text-white">External</h2>
          <p className="mt-2 text-sm text-slate-400">
            Trino, Spark, or ClickHouse when you set routing.external_engine. Until then, oversized scans refuse to run.
          </p>
        </article>
      </div>
    </div>
  );
}
