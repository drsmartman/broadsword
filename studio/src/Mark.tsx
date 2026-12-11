export default function Mark({ className = "h-8 w-8" }: { className?: string }) {
  return (
    <svg viewBox="0 0 32 32" className={className} aria-hidden="true">
      <path fill="currentColor" d="M16 .6 20.2 6.2 18.4 17.6h-4.8L11.8 6.2 16 .6z" />
      <path fill="currentColor" d="M7.2 17.2h17.6v2.4H7.2z" />
      <path fill="currentColor" d="M14.5 19.6h3v5.6h-3z" />
      <circle cx="16" cy="27.6" r="2.3" fill="currentColor" />
    </svg>
  );
}
