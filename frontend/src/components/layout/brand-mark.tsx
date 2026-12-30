export function BrandMark({ className }: { className?: string }) {
  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 32 32"
      className={className}
      aria-hidden="true"
      focusable="false"
    >
      <rect width="32" height="32" rx="9" fill="#1d4ed8" />
      <rect x="9" y="7.5" width="14" height="4" rx="2" fill="#ffffff" />
      <rect x="7.5" y="13.5" width="17" height="4" rx="2" fill="#bfdbfe" />
      <rect x="9" y="19.5" width="14" height="4" rx="2" fill="#ffffff" />
    </svg>
  );
}
