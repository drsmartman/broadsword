import { Link, Route, Routes, useLocation, useNavigate } from "react-router-dom";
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
import StudioNav from "./StudioNav";
import Tour from "./Tour";
import ConversePage from "./pages/ConversePage";
import ObservePage from "./pages/ObservePage";
import ComputePage from "./pages/ComputePage";
import SurfacePage from "./pages/SurfacePage";
import { surfaces } from "./nav";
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
    <div className="flex h-screen flex-col bg-slate-950 text-slate-100 lg:flex-row">
      <aside className="flex max-h-72 shrink-0 flex-col border-b border-slate-800 bg-slate-900 lg:max-h-none lg:w-60 lg:border-b-0 lg:border-r">
        <Link to="/" className="flex items-center gap-2 px-4 py-4 text-white">
          <Mark className="h-7 w-7 text-sky-300" />
          <div>
            <div className="text-sm font-semibold tracking-tight">Broadsword</div>
            <div className="text-[11px] text-slate-500">
              {workspace ? workspace.name : "loading workspace…"}
            </div>
          </div>
        </Link>
        <nav className="min-h-0 flex-1 overflow-y-auto px-2 pb-4">
          <StudioNav />
        </nav>
      </aside>

      <div className="flex min-h-0 min-w-0 flex-1 flex-col">
        <header className="relative z-40 flex flex-wrap items-center justify-between gap-3 border-b border-slate-800 bg-slate-950 px-4 py-3">
          <div className="text-xs uppercase tracking-[0.16em] text-slate-500">Workspace</div>
          <div className="flex flex-wrap items-center gap-2">
            <label
              className="flex items-center gap-2 text-xs text-slate-400"
              data-tour="branch-switcher"
            >
              Branch
              <select
                className="rounded-md border border-slate-700 bg-slate-900 px-2 py-1 text-sm text-slate-100"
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
        </header>

        <main className="min-h-0 flex-1 overflow-y-auto px-4 py-6 sm:px-6">
          <div className={location.pathname === "/observe" ? "mx-auto max-w-none" : "mx-auto max-w-5xl"}>
          {sample && location.pathname !== "/observe" ? (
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
            <Route path="/converse" element={<ConversePage />} />
            <Route path="/observe" element={<ObservePage />} />
            <Route path="/observe/alerts" element={<ObservePage focus="alerts" />} />
            <Route path="/observe/flow" element={<ObservePage focus="data flow" />} />
            <Route path="/compute" element={<ComputePage />} />
            {Object.keys(surfaces).map((path) => (
              <Route key={path} path={path} element={<SurfacePage />} />
            ))}
          </Routes>
          </div>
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
