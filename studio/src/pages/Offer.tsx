import { useEffect, useState, type FormEvent } from "react";

const SIGNUP_KEY = "broadsword.hosted-signup";

const download = `git clone https://github.com/drsmartman/broadsword.git
cd broadsword
cd studio && pnpm install && pnpm build && cd ..
cargo run -p broadsword -- init my-lakehouse
cd my-lakehouse
cargo run -p broadsword -- up --studio-dir ../studio/dist`;

type Plan = "cloud" | "enterprise";

type Signup = {
  name: string;
  email: string;
  workspace: string;
  plan: Plan;
};

const plans: { id: Plan; name: string; price: string; detail: string }[] = [
  {
    id: "cloud",
    name: "Cloud",
    price: "$49",
    detail: "per workspace / month",
  },
  {
    id: "enterprise",
    name: "Enterprise",
    price: "Custom",
    detail: "several workspaces, follow-up",
  },
];

function readSignup(): Signup | null {
  try {
    const raw = localStorage.getItem(SIGNUP_KEY);
    if (!raw) return null;
    const parsed = JSON.parse(raw) as Signup;
    if (!parsed.email || !parsed.workspace) return null;
    return parsed;
  } catch {
    return null;
  }
}

export default function Offer() {
  const [signup, setSignup] = useState<Signup | null>(null);
  const [name, setName] = useState("");
  const [email, setEmail] = useState("");
  const [workspace, setWorkspace] = useState("");
  const [plan, setPlan] = useState<Plan>("cloud");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setSignup(readSignup());
  }, []);

  function onSubmit(event: FormEvent) {
    event.preventDefault();
    const next: Signup = {
      name: name.trim(),
      email: email.trim(),
      workspace: workspace.trim().toLowerCase(),
      plan,
    };
    if (next.name.length < 2) {
      setError("Add your name.");
      return;
    }
    if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(next.email)) {
      setError("Use a work email.");
      return;
    }
    if (!/^[a-z0-9][a-z0-9-]{1,30}$/.test(next.workspace)) {
      setError("Workspace names use letters, numbers, and hyphens.");
      return;
    }
    localStorage.setItem(SIGNUP_KEY, JSON.stringify(next));
    setSignup(next);
    setError(null);
  }

  return (
    <>
      <section id="offers" className="border-t border-slate-800 py-16">
        <h2 className="max-w-2xl text-3xl font-semibold tracking-tight text-white">
          Open source to run, hosted when you want it run for you.
        </h2>
        <p className="mt-3 max-w-2xl text-slate-400">
          Core is the Apache 2.0 project. Cloud is the same studio, hosted.
          Register a workspace now. No card is collected.
        </p>
        <div className="mt-10 grid gap-4 lg:grid-cols-3">
          <article className="flex flex-col rounded-2xl border border-slate-800 bg-slate-900/50 p-5">
            <div className="text-sm text-slate-400">Core</div>
            <div className="mt-2 text-3xl font-semibold text-white">$0</div>
            <p className="mt-1 text-sm text-slate-500">You build and run it.</p>
            <ul className="mt-4 space-y-2 text-sm text-slate-300">
              <li>Apache 2.0 source</li>
              <li>Laptop or your own server</li>
              <li>Catalog stays on your machine</li>
            </ul>
            <button
              type="button"
              className="mt-6 rounded-md border border-slate-600 px-4 py-2 text-center text-sm font-medium text-white"
              onClick={() => document.getElementById("download")?.scrollIntoView({ behavior: "smooth" })}
            >
              Download
            </button>
          </article>
          <article className="flex flex-col rounded-2xl border border-sky-500/50 bg-slate-900 p-5">
            <div className="text-sm text-sky-300">Cloud</div>
            <div className="mt-2 text-3xl font-semibold text-white">$49</div>
            <p className="mt-1 text-sm text-slate-500">per workspace / month</p>
            <ul className="mt-4 space-y-2 text-sm text-slate-300">
              <li>Hosted Studio</li>
              <li>Branches, SQL, and agent rules</li>
              <li>Billing is not connected yet</li>
            </ul>
            <button
              type="button"
              className="mt-6 rounded-md bg-sky-400 px-4 py-2 text-center text-sm font-semibold text-slate-950"
              onClick={() => document.getElementById("signup")?.scrollIntoView({ behavior: "smooth" })}
            >
              Register
            </button>
          </article>
          <article className="flex flex-col rounded-2xl border border-slate-800 bg-slate-900/50 p-5">
            <div className="text-sm text-slate-400">Enterprise</div>
            <div className="mt-2 text-3xl font-semibold text-white">Custom</div>
            <p className="mt-1 text-sm text-slate-500">Several workspaces.</p>
            <ul className="mt-4 space-y-2 text-sm text-slate-300">
              <li>More than one workspace</li>
              <li>Same open catalog</li>
              <li>No invoice until billing is on</li>
            </ul>
            <button
              type="button"
              className="mt-6 rounded-md border border-slate-600 px-4 py-2 text-center text-sm font-medium text-white"
              onClick={() => {
                setPlan("enterprise");
                document.getElementById("signup")?.scrollIntoView({ behavior: "smooth" });
              }}
            >
              Register
            </button>
          </article>
        </div>
      </section>

      <section id="download" className="border-t border-slate-800 py-16">
        <h2 className="text-3xl font-semibold tracking-tight text-white">Download Core</h2>
        <p className="mt-3 max-w-2xl text-slate-400">
          There is no packaged binary yet. Clone the repo and build it. You need
          Rust 1.85+, Node.js 20+, and pnpm. Then open http://localhost:8080.
        </p>
        <pre className="mt-6 overflow-x-auto rounded-2xl border border-slate-800 bg-slate-900/70 p-5 text-sm leading-6 text-slate-200">
          {download}
        </pre>
        <p className="mt-4 text-sm text-slate-500">
          Source:{" "}
          <a
            className="text-sky-300"
            href="https://github.com/drsmartman/broadsword"
          >
            github.com/drsmartman/broadsword
          </a>
        </p>
      </section>

      <section id="signup" className="border-t border-slate-800 py-16">
        <h2 className="text-3xl font-semibold tracking-tight text-white">
          Register a hosted workspace
        </h2>
        <p className="mt-3 max-w-2xl text-slate-400">
          Cloud is {plans[0].price} {plans[0].detail}. Enterprise is{" "}
          {plans[1].price.toLowerCase()}. No payment is taken on this form.
        </p>
        {signup ? (
          <div className="mt-8 max-w-xl rounded-2xl border border-emerald-500/40 bg-emerald-500/10 p-5">
            <div className="text-sm text-emerald-300">Registered</div>
            <p className="mt-2 text-lg text-white">
              {signup.workspace} is registered for{" "}
              {signup.plan === "cloud" ? "Cloud at $49 per month" : "Enterprise"}.
            </p>
            <p className="mt-2 text-sm text-slate-300">
              {signup.name}, {signup.email}. No charge today. This registration is
              saved in this browser.
            </p>
            <button
              type="button"
              className="mt-4 rounded-md border border-slate-600 px-4 py-2 text-sm text-white"
              onClick={() => {
                localStorage.removeItem(SIGNUP_KEY);
                setSignup(null);
              }}
            >
              Register a different workspace
            </button>
          </div>
        ) : (
          <form onSubmit={onSubmit} className="mt-8 max-w-xl space-y-4">
            <label className="block text-sm text-slate-300">
              Name
              <input
                className="mt-1 w-full rounded-md border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100"
                value={name}
                autoComplete="name"
                onChange={(event) => setName(event.target.value)}
              />
            </label>
            <label className="block text-sm text-slate-300">
              Work email
              <input
                className="mt-1 w-full rounded-md border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100"
                type="email"
                value={email}
                autoComplete="email"
                onChange={(event) => setEmail(event.target.value)}
              />
            </label>
            <label className="block text-sm text-slate-300">
              Workspace name
              <input
                className="mt-1 w-full rounded-md border border-slate-700 bg-slate-950 px-3 py-2 text-slate-100"
                value={workspace}
                placeholder="acme"
                onChange={(event) => setWorkspace(event.target.value)}
              />
            </label>
            <fieldset className="space-y-2">
              <legend className="text-sm text-slate-300">Plan</legend>
              {plans.map((item) => (
                <label key={item.id} className="flex items-center gap-2 text-sm text-slate-200">
                  <input
                    type="radio"
                    name="plan"
                    value={item.id}
                    checked={plan === item.id}
                    onChange={() => setPlan(item.id)}
                  />
                  {item.name} · {item.price} {item.id === "cloud" ? item.detail : ""}
                </label>
              ))}
            </fieldset>
            {error ? <p className="text-sm text-rose-300">{error}</p> : null}
            <button
              type="submit"
              className="rounded-md bg-sky-400 px-5 py-3 text-sm font-semibold text-slate-950"
            >
              Register workspace
            </button>
          </form>
        )}
      </section>
    </>
  );
}
