import { useState, type FormEvent } from "react";

export default function ConversePage() {
  const [draft, setDraft] = useState("");
  const [notice, setNotice] = useState<string | null>(null);

  function onSubmit(event: FormEvent) {
    event.preventDefault();
    if (draft.trim() === "") return;
    setNotice("The workspace agent is not connected yet. This thread will cover catalog, SQL, branches, pipelines, quality, and guardrails.");
    setDraft("");
  }

  return (
    <div className="flex min-h-[32rem] flex-col rounded-2xl border border-slate-800 bg-slate-900/50">
      <div className="border-b border-slate-800 px-5 py-4">
        <h1 className="text-2xl font-semibold text-white">Converse</h1>
        <p className="mt-1 max-w-2xl text-sm leading-6 text-slate-400">
          One thread for the whole workspace. Ask about a table, open a branch,
          run SQL, or check a guardrail without leaving the conversation.
        </p>
      </div>
      <div className="flex-1 px-5 py-6">
        {notice ? (
          <p className="max-w-xl rounded-xl border border-slate-800 bg-slate-950 px-4 py-3 text-sm leading-6 text-slate-300">
            {notice}
          </p>
        ) : (
          <p className="max-w-xl text-sm leading-6 text-slate-500">
            The thread is empty. Agents and MCP sit behind this view, same rules
            as everywhere else: no writes to main, PII masked for the agent role.
          </p>
        )}
      </div>
      <form onSubmit={onSubmit} className="flex gap-2 border-t border-slate-800 p-3">
        <label className="sr-only" htmlFor="converse-prompt">
          Ask the workspace
        </label>
        <input
          id="converse-prompt"
          className="min-w-0 flex-1 rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-100"
          placeholder="Ask the workspace"
          value={draft}
          onChange={(event) => setDraft(event.target.value)}
        />
        <button
          type="submit"
          className="rounded-lg bg-sky-400 px-4 py-2 text-sm font-semibold text-slate-950"
        >
          Send
        </button>
      </form>
    </div>
  );
}
