import { Link, NavLink, Route, Routes, useLocation, useNavigate } from "react-router-dom";
import { useCallback, useEffect, useState } from "react";
import {
  fetchBranches,
  fetchWorkspace,
  getStoredBranch,
  setStoredBranch,
  switchBranch,
  getDataMode,
  type BranchInfo,
  type WorkspaceInfo,
} from "./api";
import { guideSections, TOUR_STORAGE_KEY } from "./guide";
import Mark from "./Mark";
import Tour from "./Tour";
import HomePage from "./pages/HomePage";
import OverviewPage from "./pages/OverviewPage";
import ConfigPage from "./pages/ConfigPage";
import ValidationPage from "./pages/ValidationPage";
import ExplorerPage from "./pages/ExplorerPage";
import SqlPage from "./pages/SqlPage";
import DiffPage from "./pages/DiffPage";
import GovernancePage from "./pages/GovernancePage";
import PipelinesPage from "./pages/PipelinesPage";
import NotebookPage from "./pages/NotebookPage";
import GuidePage from "./pages/GuidePage";

const navClass = ({ isActive }: { isActive: boolean }) =>
  [
    "block rounded-md px-3 py-2 text-sm font-medium transition",
    isActive
      ? "bg-sky-500/20 text-sky-200"
      : "text-slate-300 hover:bg-slate-800 hover:text-white",
  ].join(" ");

export default function App() {
  const navigate = useNavigate();
  const location = useLocation();
  const [workspace, setWorkspace] = useState<WorkspaceInfo | null>(null);
  const [branches, setBranches] = useState<BranchInfo[]>([]);
  const [branch, setBranch] = useState<string>(getStoredBranch() || "main");
  const [error, setError] = useState<string | null>(null);
  const [tick, setTick] = useState(0);
  const [sample, setSample] = useState(false);
  const [tourStep, setTourStep] = useState<number | null>(null);

  const finishTour = useCallback(() => {
    localStorage.setItem(TOUR_STORAGE_KEY, "1");
    setTourStep(null);
  }, []);

  const startTour = useCallback(() => {
    localStorage.removeItem(TOUR_STORAGE_KEY);
    setTourStep(0);
    navigate(guideSections[0].route);
  }, [navigate]);

  useEffect(() => {
    Promise.all([fetchWorkspace(), fetchBranches()])
      .then(([ws, br]) => {
        setWorkspace(ws);
        setBranches(br);
        const initial = getStoredBranch() || ws.current_branch || "main";
        setBranch(initial);
        setStoredBranch(initial);
        setSample(getDataMode() === "sample");
      })
      .catch((err: Error) => setError(err.message));
  }, [tick]);

  async function onBranchChange(next: string) {
    try {
      await switchBranch(next);
      setBranch(next);
      setTick((t) => t + 1);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }

  if (location.pathname === "/") {
    return <HomePage onStartTour={startTour} />;
  }

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100">
      <header className="relative z-40 border-b border-slate-800 bg-slate-900/80 backdrop-blur">
        <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-3 px-4 py-3">
          <Link to="/" className="flex items-center gap-3">
            <Mark className="h-8 w-8 text-sky-300" />
            <div>
              <div className="text-sm font-semibold tracking-wide text-white">Broadsword</div>
              <div className="text-xs text-slate-400">
                {workspace ? workspace.name : "loading workspace…"}
              </div>
            </div>
          </Link>
          <div className="flex flex-wrap items-center gap-2">
            <div className="text-right">
              <label
                className="flex items-center gap-2 text-xs text-slate-400"
                data-tour="branch-switcher"
              >
                Branch
                <select
                  className="rounded-md border border-slate-700 bg-slate-950 px-2 py-1 text-sm text-slate-100"
                  value={branch}
                  aria-label="Branch"
                  onChange={(e) => onBranchChange(e.target.value)}
                >
                  {branches.map((b) => (
                    <option key={b.name} value={b.name}>
                      {b.local === false ? `${b.name} (name only)` : b.name}
                    </option>
                  ))}
                </select>
              </label>
              <div className="mt-1 text-[11px] text-slate-500">Names in branches.txt</div>
            </div>
            <button
              type="button"
              className="rounded-md border border-slate-700 px-2 py-1 text-xs text-slate-200"
              onClick={startTour}
            >
              Tour
            </button>
            {workspace?.healthy ? (
              <span className="rounded-full bg-emerald-500/15 px-2 py-1 text-xs text-emerald-300">
                healthy
              </span>
            ) : (
              <span className="rounded-full bg-amber-500/15 px-2 py-1 text-xs text-amber-300">
                checking
              </span>
            )}
          </div>
        </div>
      </header>

      <div className="mx-auto flex w-full max-w-6xl flex-col gap-6 px-4 py-6 lg:flex-row">
        <nav className="relative z-20 flex shrink-0 flex-wrap gap-1 lg:w-52 lg:flex-col">
          <NavLink to="/" end className={navClass}>
            Home
          </NavLink>
          <NavLink to="/overview" className={navClass} data-tour="nav-overview">
            Overview
          </NavLink>
          <NavLink to="/guide" className={navClass} data-tour="nav-guide">
            Guide
          </NavLink>
          <NavLink to="/explorer" className={navClass}>
            Explorer
          </NavLink>
          <NavLink to="/sql" className={navClass}>
            SQL
          </NavLink>
          <NavLink to="/diff" className={navClass}>
            Diff
          </NavLink>
          <NavLink to="/pipelines" className={navClass}>
            Pipelines
          </NavLink>
          <NavLink to="/governance" className={navClass}>
            Governance
          </NavLink>
          <NavLink to="/notebook" className={navClass}>
            Notebook
          </NavLink>
          <NavLink to="/config" className={navClass}>
            Config
          </NavLink>
          <NavLink to="/validation" className={navClass}>
            Validation
          </NavLink>
        </nav>

        <main className="relative z-0 min-w-0 flex-1">
          {sample ? (
            <div className="mb-4 rounded-xl border border-amber-500/40 bg-amber-500/10 p-4 text-sm text-amber-100">
              Sample workspace. This view uses the demo lakehouse until a Broadsword control plane is connected.
            </div>
          ) : null}
          {error ? (
            <div className="mb-4 rounded-xl border border-rose-500/40 bg-rose-500/10 p-4 text-rose-100">
              {error}
            </div>
          ) : null}
          <Routes>
            <Route path="/overview" element={<OverviewPage workspace={workspace} />} />
            <Route path="/guide" element={<GuidePage onStartTour={startTour} />} />
            <Route
              path="/explorer"
              element={
                <ExplorerPage
                  branch={branch}
                  onCreated={async (name) => {
                    await switchBranch(name);
                    setBranch(name);
                    setTick((t) => t + 1);
                  }}
                />
              }
            />
            <Route path="/sql" element={<SqlPage branch={branch} />} />
            <Route path="/diff" element={<DiffPage branch={branch} />} />
            <Route path="/pipelines" element={<PipelinesPage />} />
            <Route path="/governance" element={<GovernancePage />} />
            <Route path="/notebook" element={<NotebookPage />} />
            <Route path="/config" element={<ConfigPage workspace={workspace} />} />
            <Route path="/validation" element={<ValidationPage />} />
          </Routes>
        </main>
      </div>
      {tourStep !== null ? (
        <Tour
          step={tourStep}
          onStep={setTourStep}
          onClose={finishTour}
          onOpenGuide={() => {
            finishTour();
            navigate("/guide");
          }}
        />
      ) : null}
    </div>
  );
}
