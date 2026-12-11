import { guideSections } from "../guide";

const start = `cargo run -p broadsword -- init my-lakehouse
cd my-lakehouse
cargo run -p broadsword -- up --studio-dir ../studio/dist`;

export default function GuidePage({ onStartTour }: { onStartTour: () => void }) {
  return (
    <div className="space-y-8">
      <div>
        <h1 className="text-2xl font-semibold text-white">User guide</h1>
        <p className="mt-2 max-w-2xl text-sm leading-6 text-slate-300">
          Broadsword is a studio over an Iceberg lakehouse. You keep business
          context in Git, change data on a branch, and let agents in through
          rules they cannot skip. This page follows the table{" "}
          <code className="text-sky-300">analytics.example_events</code>, which{" "}
          <code className="text-sky-300">init</code> seeds with two rows.
        </p>
        <button
          type="button"
          className="mt-4 rounded-md bg-sky-500 px-4 py-2 text-sm font-medium text-slate-950"
          onClick={onStartTour}
        >
          Start the tour
        </button>
      </div>

      <section className="space-y-2">
        <h2 className="text-lg font-medium text-white">Open the workspace</h2>
        <p className="max-w-2xl text-sm leading-6 text-slate-300">
          From the repo, create a workspace and start Studio at{" "}
          <code className="text-sky-300">http://localhost:8080</code>. If the
          control plane is not running, Studio opens a sample workspace with
          the same table, a <code className="text-sky-300">feat/mrr</code>{" "}
          branch, and the same guardrails, so you can still click through.
        </p>
        <pre className="overflow-x-auto rounded-xl border border-slate-800 bg-slate-900/60 p-4 text-sm text-slate-200">
          {start}
        </pre>
      </section>

      {guideSections.map((section, index) => (
        <section key={section.id} className="space-y-2">
          <h2 className="text-lg font-medium text-white">
            {index + 1}. {section.title}
          </h2>
          {section.paragraphs.map((paragraph) => (
            <p key={paragraph} className="max-w-2xl text-sm leading-6 text-slate-300">
              {paragraph}
            </p>
          ))}
          {section.commands?.map((command) => (
            <div key={command.label}>
              <div className="mb-1 text-xs uppercase tracking-wide text-slate-500">
                {command.label}
              </div>
              <pre className="overflow-x-auto rounded-xl border border-slate-800 bg-slate-900/60 p-4 text-sm text-slate-200">
                {command.code}
              </pre>
            </div>
          ))}
        </section>
      ))}

      <p className="max-w-2xl text-sm leading-6 text-slate-400">
        Pipelines, Notebook, Config, and Validation are the rest of Studio.
        Config shows the two YAML files. Validation lints them. The same walkthrough
        is in <code className="text-sky-300">docs/USER-GUIDE.md</code>.
      </p>
    </div>
  );
}
