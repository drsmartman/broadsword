import { Link } from "react-router-dom";
import Mark from "../Mark";
import Offer from "./Offer";

function scrollTo(id: string) {
  document.getElementById(id)?.scrollIntoView({ behavior: "smooth" });
}

const pillars = [
  {
    title: "Context in Git",
    body: "project.yaml says where the data lives and who may write production. context.yaml holds the business meaning: domains, metrics, and PII tags. Both files travel with the repo.",
  },
  {
    title: "Branches without copies",
    body: "A branch is a named set of Iceberg snapshot pointers. Creating feat/mrr does not copy the table files. main stays the production catalog.",
  },
  {
    title: "Agents with rules",
    body: "Cursor or Claude connects over MCP. An agent session cannot write main. Columns tagged pii: true, such as email, are masked for that role.",
  },
];

const steps = [
  { name: "Workspace", detail: "init seeds analytics.example_events with two rows." },
  { name: "Branch", detail: "Create a feature branch. The name lands in branches.txt." },
  { name: "SQL", detail: "Queries run on the branch in the header." },
  { name: "Diff", detail: "See which tables and rows moved before you merge." },
  { name: "Guardrails", detail: "Read the rules an agent cannot skip." },
];

export default function HomePage({ onStartTour }: { onStartTour: () => void }) {
  return (
    <div className="relative min-h-screen bg-slate-950 text-slate-100">
      <div className="pointer-events-none absolute inset-x-0 top-0 h-[32rem] bg-[radial-gradient(ellipse_at_top,rgba(56,189,248,0.18),transparent_60%)]" />
      <header className="relative border-b border-slate-800/80">
        <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-4 px-6 py-4">
          <Link to="/" className="flex items-center gap-2 text-white">
            <Mark className="h-8 w-8 text-sky-300" />
            <span className="text-lg font-semibold tracking-tight">Broadsword</span>
          </Link>
          <nav className="flex items-center gap-2 text-sm">
            <button type="button" className="rounded-md px-3 py-2 text-slate-300 hover:text-white" onClick={() => scrollTo("product")}>
              Product
            </button>
            <button type="button" className="rounded-md px-3 py-2 text-slate-300 hover:text-white" onClick={() => scrollTo("download")}>
              Download
            </button>
            <button type="button" className="rounded-md px-3 py-2 text-slate-300 hover:text-white" onClick={() => scrollTo("signup")}>
              Cloud
            </button>
            <Link
              to="/overview"
              className="rounded-md border border-slate-700 px-3 py-2 text-slate-100"
            >
              Open studio
            </Link>
          </nav>
        </div>
      </header>

      <main className="relative mx-auto max-w-6xl px-6">
        <section className="grid items-center gap-12 py-16 lg:grid-cols-[1.1fr_0.9fr] lg:py-24">
          <div>
            <p className="text-sm font-medium uppercase tracking-[0.18em] text-sky-300">
              Open data and AI studio
            </p>
            <h1 className="mt-4 max-w-xl text-5xl font-semibold tracking-tight text-white sm:text-6xl">
              One studio for the lakehouse and the agents on it.
            </h1>
            <p className="mt-6 max-w-xl text-lg leading-8 text-slate-300">
              Broadsword is an open control plane over Apache Iceberg. Business meaning
              stays in Git. A branch is a pointer, not a copy. An agent can read, and it
              cannot write production.
            </p>
            <div className="mt-8 flex flex-wrap gap-3">
              <Link
                to="/overview"
                className="rounded-md bg-sky-400 px-5 py-3 text-sm font-semibold text-slate-950"
              >
                Open the workspace
              </Link>
              <button
                type="button"
                className="rounded-md border border-slate-600 px-5 py-3 text-sm font-medium text-white"
                onClick={onStartTour}
              >
                Take the tour
              </button>
            </div>
            <p className="mt-6 text-sm text-slate-500">
              Apache 2.0. No JVM. A laptop is enough to start.
            </p>
          </div>

          <div className="rounded-2xl border border-slate-700/80 bg-slate-900/80 p-5 shadow-2xl shadow-sky-950/40">
            <div className="mb-4 flex items-center justify-between text-xs text-slate-400">
              <span className="flex items-center gap-2 text-slate-200">
                <Mark className="h-4 w-4 text-sky-300" />
                broadsword-demo
              </span>
              <span className="rounded-full border border-slate-700 px-2 py-1">branch main</span>
            </div>
            <div className="rounded-xl border border-slate-800 bg-slate-950 p-4">
              <div className="text-xs uppercase tracking-wide text-slate-500">Table</div>
              <div className="mt-1 font-medium text-white">analytics.example_events</div>
              <table className="mt-4 w-full text-left text-sm">
                <thead className="text-xs text-slate-500">
                  <tr>
                    <th className="pb-2 font-medium">event_id</th>
                    <th className="pb-2 font-medium">email</th>
                  </tr>
                </thead>
                <tbody className="text-slate-200">
                  <tr>
                    <td className="py-1">1</td>
                    <td>ada@example.com</td>
                  </tr>
                  <tr>
                    <td className="py-1">2</td>
                    <td>grace@example.com</td>
                  </tr>
                </tbody>
              </table>
            </div>
            <div className="mt-3 grid grid-cols-2 gap-3 text-sm">
              <div className="rounded-xl border border-slate-800 px-3 py-3">
                <div className="text-xs text-slate-500">feat/mrr</div>
                <div className="mt-1 text-slate-100">ahead of main</div>
              </div>
              <div className="rounded-xl border border-slate-800 px-3 py-3">
                <div className="text-xs text-slate-500">Agent writes</div>
                <div className="mt-1 text-emerald-300">blocked on main</div>
              </div>
            </div>
          </div>
        </section>

        <section id="product" className="border-t border-slate-800 py-16">
          <h2 className="max-w-2xl text-3xl font-semibold tracking-tight text-white">
            The data platform pieces, in one place.
          </h2>
          <p className="mt-3 max-w-2xl text-slate-400">
            Storage, SQL, branches, pipelines, and a door for agents. The catalog stays
            Iceberg, so Spark, Trino, and PyIceberg can still read it.
          </p>
          <div className="mt-10 grid gap-4 md:grid-cols-3">
            {pillars.map((pillar) => (
              <article key={pillar.title} className="rounded-2xl border border-slate-800 bg-slate-900/50 p-5">
                <h3 className="text-lg font-medium text-white">{pillar.title}</h3>
                <p className="mt-3 text-sm leading-6 text-slate-300">{pillar.body}</p>
              </article>
            ))}
          </div>
        </section>

        <section id="path" className="border-t border-slate-800 py-16">
          <h2 className="text-3xl font-semibold tracking-tight text-white">
            Five minutes, one table.
          </h2>
          <p className="mt-3 max-w-2xl text-slate-400">
            init already loaded analytics.example_events. The studio tour follows that
            table. You can walk it yourself.
          </p>
          <ol className="mt-10 grid gap-4 sm:grid-cols-2 lg:grid-cols-5">
            {steps.map((step, index) => (
              <li key={step.name} className="rounded-2xl border border-slate-800 p-4">
                <div className="text-sm font-medium text-sky-300">0{index + 1}</div>
                <div className="mt-2 font-medium text-white">{step.name}</div>
                <p className="mt-2 text-sm leading-6 text-slate-400">{step.detail}</p>
              </li>
            ))}
          </ol>
        </section>

        <Offer />

        <section className="border-t border-slate-800 py-16">
          <div className="flex flex-wrap items-end justify-between gap-6">
            <div>
              <h2 className="text-3xl font-semibold tracking-tight text-white">
                Open the seeded workspace.
              </h2>
              <p className="mt-3 max-w-xl text-slate-400">
                If the control plane is not connected, Studio still opens the demo
                lakehouse so you can click through the same path.
              </p>
            </div>
            <div className="flex flex-wrap gap-3">
              <Link
                to="/overview"
                className="rounded-md bg-sky-400 px-5 py-3 text-sm font-semibold text-slate-950"
              >
                Open the workspace
              </Link>
              <Link
                to="/guide"
                className="rounded-md border border-slate-600 px-5 py-3 text-sm font-medium text-white"
              >
                Read the guide
              </Link>
            </div>
          </div>
        </section>
      </main>
    </div>
  );
}
