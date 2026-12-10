import { useId } from "react";

/**
 * The Cardloader mark, the same as the app icon (assets/app-icon.svg) and cardloader.ai's logo: a card being
 * loaded onto a stack, on a gradient from #7EA7FF to #0036AC.
 */
export default function Logo({ className }: { className?: string }) {
  // Two logos can be on screen at once (the sidebar and the setup wizard), so each gradient needs its own id.
  const id = `logo-${useId().replace(/[^\w-]/g, "")}`;
  return (
    <svg viewBox="64 64 896 896" className={className} aria-hidden>
      <defs>
        <linearGradient id={id} x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" stopColor="#7EA7FF" />
          <stop offset="1" stopColor="#0036AC" />
        </linearGradient>
      </defs>
      <rect x="64" y="64" width="896" height="896" rx="200" fill={`url(#${id})`} />
      <g transform="translate(160 160) scale(11)">
        <rect
          x="9"
          y="12"
          width="28"
          height="40"
          rx="4"
          transform="rotate(-12 23 32)"
          stroke="#fff"
          strokeWidth="3.5"
          fill="none"
          opacity="0.55"
        />
        <rect x="24" y="8" width="30" height="42" rx="4.5" fill="#fff" />
        <path
          d="M39 20v17m0 0-6.5-6.5M39 37l6.5-6.5"
          stroke="#0b2a5b"
          strokeWidth="3.5"
          strokeLinecap="round"
          strokeLinejoin="round"
          fill="none"
        />
        <rect x="31" y="42" width="16" height="3" rx="1.5" fill="#0b2a5b" />
      </g>
    </svg>
  );
}
