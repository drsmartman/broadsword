import { NavLink } from "react-router-dom";
import { studioNav } from "./nav";

const itemClass = ({ isActive }: { isActive: boolean }) =>
  [
    "block rounded-md px-2 py-1.5 text-[13px] transition",
    isActive ? "bg-sky-400/15 text-sky-100" : "text-slate-400 hover:bg-slate-800 hover:text-slate-100",
  ].join(" ");

export default function StudioNav() {
  return (
    <div className="space-y-4">
      {studioNav.map((group) => (
        <div key={group.label}>
          <div className="px-2 pb-1 text-[10px] font-medium uppercase tracking-[0.16em] text-slate-500">
            {group.label}
          </div>
          <div className="space-y-0.5">
            {group.items.map((item) => (
              <NavLink
                key={`${group.label}-${item.label}`}
                to={item.to}
                end={item.to === "/"}
                className={itemClass}
                data-tour={item.tour}
              >
                {item.label}
              </NavLink>
            ))}
          </div>
        </div>
      ))}
    </div>
  );
}
