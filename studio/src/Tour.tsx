import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { useNavigate } from "react-router-dom";
import { guideSections } from "./guide";

type Rect = { top: number; left: number; width: number; height: number };

export default function Tour({
  step,
  onStep,
  onClose,
  onOpenGuide,
}: {
  step: number;
  onStep: (next: number) => void;
  onClose: () => void;
  onOpenGuide: () => void;
}) {
  const navigate = useNavigate();
  const section = guideSections[step];
  const [rect, setRect] = useState<Rect | null>(null);
  const [cardPos, setCardPos] = useState({ top: 16, left: 16 });
  const cardRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!section) return;
    navigate(section.route);
  }, [navigate, section]);

  useLayoutEffect(() => {
    if (!section) return;
    let cancelled = false;
    let frames = 0;
    let raf = 0;

    const measure = () => {
      if (cancelled) return;
      const el = document.querySelector(`[data-tour="${section.target}"]`);
      if (!el && frames < 30) {
        frames += 1;
        raf = requestAnimationFrame(measure);
        return;
      }
      if (el) {
        el.scrollIntoView({ block: "nearest", inline: "nearest" });
      }
      const box = el?.getBoundingClientRect();
      setRect(
        box
          ? { top: box.top, left: box.left, width: box.width, height: box.height }
          : null,
      );
    };

    measure();
    const onMove = () => {
      const el = document.querySelector(`[data-tour="${section.target}"]`);
      const box = el?.getBoundingClientRect();
      setRect(
        box
          ? { top: box.top, left: box.left, width: box.width, height: box.height }
          : null,
      );
    };
    const poll = window.setInterval(onMove, 200);
    window.addEventListener("resize", onMove);
    window.addEventListener("scroll", onMove, true);
    return () => {
      cancelled = true;
      cancelAnimationFrame(raf);
      window.clearInterval(poll);
      window.removeEventListener("resize", onMove);
      window.removeEventListener("scroll", onMove, true);
    };
  }, [section]);

  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      if (event.key === "Escape") onClose();
    }
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  const hole = spotlight(rect);

  useLayoutEffect(() => {
    const card = cardRef.current;
    if (!card) return;
    const box = card.getBoundingClientRect();
    const next = placeCard(hole, box.width, box.height);
    setCardPos((current) =>
      current.top === next.top && current.left === next.left ? current : next,
    );
  }, [hole, step]);

  useEffect(() => {
    cardRef.current?.querySelector("button")?.focus();
  }, [step]);

  if (!section) return null;

  const last = step === guideSections.length - 1;

  return (
    <div className="contents">
      {hole ? (
        <>
          <div
            className="fixed z-30 bg-slate-950/75"
            style={{ top: 0, left: 0, right: 0, height: hole.top }}
          />
          <div
            className="fixed z-30 bg-slate-950/75"
            style={{ top: hole.top + hole.height, left: 0, right: 0, bottom: 0 }}
          />
          <div
            className="fixed z-30 bg-slate-950/75"
            style={{ top: hole.top, left: 0, width: hole.left, height: hole.height }}
          />
          <div
            className="fixed z-30 bg-slate-950/75"
            style={{
              top: hole.top,
              left: hole.left + hole.width,
              right: 0,
              height: hole.height,
            }}
          />
          <div
            className="pointer-events-none fixed z-30 rounded-lg ring-2 ring-sky-400"
            style={hole}
          />
        </>
      ) : (
        <div className="fixed inset-0 z-30 bg-slate-950/75" />
      )}
      <div
        ref={cardRef}
        role="dialog"
        aria-modal="false"
        aria-labelledby="tour-title"
        className="fixed z-50 w-[min(24rem,calc(100vw-2rem))] rounded-xl border border-slate-700 bg-slate-900 p-4 shadow-2xl"
        style={{ top: cardPos.top, left: cardPos.left }}
      >
        <div className="mb-2 text-xs uppercase tracking-wide text-slate-500">
          {step + 1} of {guideSections.length}
        </div>
        <h2 id="tour-title" className="text-base font-semibold text-white">
          {section.title}
        </h2>
        <p className="mt-2 text-sm leading-6 text-slate-300">{section.tour}</p>
        <div className="mt-4 flex flex-wrap items-center gap-2">
          {step > 0 ? (
            <button
              type="button"
              className="rounded-md border border-slate-700 px-3 py-1.5 text-sm text-slate-100"
              onClick={() => onStep(step - 1)}
            >
              Back
            </button>
          ) : null}
          {last ? (
            <button
              type="button"
              className="rounded-md bg-sky-500 px-3 py-1.5 text-sm font-medium text-slate-950"
              onClick={onClose}
            >
              Done
            </button>
          ) : (
            <button
              type="button"
              className="rounded-md bg-sky-500 px-3 py-1.5 text-sm font-medium text-slate-950"
              onClick={() => onStep(step + 1)}
            >
              Next
            </button>
          )}
          {last ? (
            <button
              type="button"
              className="rounded-md border border-slate-700 px-3 py-1.5 text-sm text-slate-100"
              onClick={onOpenGuide}
            >
              Open the guide
            </button>
          ) : (
            <button
              type="button"
              className="rounded-md px-3 py-1.5 text-sm text-slate-400"
              onClick={onClose}
            >
              Skip
            </button>
          )}
        </div>
      </div>
    </div>
  );
}

function spotlight(rect: Rect | null) {
  if (!rect) return null;
  const pad = 6;
  return {
    top: Math.max(8, rect.top - pad),
    left: Math.max(8, rect.left - pad),
    width: rect.width + pad * 2,
    height: rect.height + pad * 2,
  };
}

function placeCard(
  hole: { top: number; left: number; width: number; height: number } | null,
  cardWidth: number,
  cardHeight: number,
) {
  const margin = 16;
  const gap = 12;
  const maxLeft = Math.max(margin, window.innerWidth - cardWidth - margin);
  const maxTop = Math.max(margin, window.innerHeight - cardHeight - margin);
  if (!hole) return { top: maxTop, left: margin };

  const candidates = [
    { top: hole.top + hole.height + gap, left: hole.left },
    { top: hole.top - cardHeight - gap, left: hole.left },
    { top: hole.top, left: hole.left + hole.width + gap },
    { top: hole.top, left: hole.left - cardWidth - gap },
    { top: maxTop, left: margin },
    { top: margin, left: maxLeft },
    { top: maxTop, left: maxLeft },
    { top: margin, left: margin },
  ];

  for (const candidate of candidates) {
    const top = Math.round(Math.min(Math.max(candidate.top, margin), maxTop));
    const left = Math.round(Math.min(Math.max(candidate.left, margin), maxLeft));
    const card = { left, top, right: left + cardWidth, bottom: top + cardHeight };
    const target = {
      left: hole.left - gap,
      top: hole.top - gap,
      right: hole.left + hole.width + gap,
      bottom: hole.top + hole.height + gap,
    };
    const overlaps =
      card.left < target.right &&
      card.right > target.left &&
      card.top < target.bottom &&
      card.bottom > target.top;
    if (!overlaps) return { top, left };
  }
  return { top: maxTop, left: margin };
}
