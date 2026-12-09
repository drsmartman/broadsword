import { useEffect, useState } from "react";

type NotebookInfo = {
  installed: boolean;
  notebook: string;
  start: string;
};

export default function NotebookPage() {
  const [info, setInfo] = useState<NotebookInfo | null>(null);

  useEffect(() => {
    fetch("/api/v1/notebook")
      .then(async (res) => {
        if (!res.ok) throw new Error(String(res.status));
        return res.json();
      })
      .then(setInfo)
      .catch(() =>
        setInfo({
          installed: false,
          notebook: "notebooks/overview.py",
          start: "broadsword notebook",
        }),
      );
  }, []);

  return (
    <div className="space-y-4">
      <h1 className="text-2xl font-semibold text-white">Notebook</h1>
      <p className="text-sm text-slate-400">
        Marimo notebook for the active workspace. Start it with{" "}
        <code className="text-sky-300">{info?.start ?? "broadsword notebook"}</code>.
      </p>
      <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-4 text-sm text-slate-200">
        <div>File: {info?.notebook ?? "notebooks/overview.py"}</div>
        <div className="mt-1">
          marimo: {info?.installed ? "installed" : "not installed on this node"}
        </div>
      </div>
    </div>
  );
}