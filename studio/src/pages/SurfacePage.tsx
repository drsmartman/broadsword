import { useLocation } from "react-router-dom";
import { surfaces } from "../nav";

export default function SurfacePage() {
  const { pathname } = useLocation();
  const surface = surfaces[pathname];
  if (!surface) {
    return <p className="text-slate-400">This part of the workspace is not mapped yet.</p>;
  }

  return (
    <div className="space-y-6">
      <div>
        <p className="text-xs uppercase tracking-[0.16em] text-sky-300">Next</p>
        <h1 className="mt-2 text-2xl font-semibold text-white">{surface.title}</h1>
        <p className="mt-2 max-w-2xl text-sm leading-6 text-slate-300">{surface.lede}</p>
      </div>
      <ul className="grid gap-3 sm:grid-cols-3">
        {surface.points.map((point) => (
          <li
            key={point}
            className="rounded-xl border border-slate-800 bg-slate-900/70 px-4 py-3 text-sm text-slate-200"
          >
            {point}
          </li>
        ))}
      </ul>
    </div>
  );
}
