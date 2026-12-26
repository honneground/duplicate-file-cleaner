/** Clean rounded-square Teal brand mark matching the Duplicate File Cleaner icon. */
export function AppMark({ className }: { className?: string }) {
  return (
    <svg className={className} viewBox="0 0 512 512" aria-hidden="true">
      <rect x="28" y="28" width="456" height="456" rx="112" fill="#0B6B6B" />
      <g transform="translate(256 258) scale(3.18)">
        <g transform="rotate(-14) translate(-14 -5)">
          <rect x="-33" y="-40" width="66" height="80" rx="12" fill="#FFCFAD" />
        </g>
        <g transform="rotate(8) translate(12 5)">
          <rect x="-34" y="-41" width="68" height="82" rx="12" fill="#F4FFFD" />
          <g transform="translate(0 0.5)">
            <path
              d="M-3.64 -23.91 Q0 -26 3.64 -23.91 L19.86 -14.59 Q23.5 -12.5 23.5 -8.3 L23.5 9.3 Q23.5 13.5 19.86 15.59 L3.64 24.91 Q0 27 -3.64 24.91 L-19.86 15.59 Q-23.5 13.5 -23.5 9.3 L-23.5 -8.3 Q-23.5 -12.5 -19.86 -14.59 Z"
              fill="#BADAD9"
            />
            <path
              d="M0 1 L22.59 -11.97 Q23.5 -10.4 23.5 -8.3 L23.5 9.3 Q23.5 13.5 19.86 15.59 L3.64 24.91 Q1.82 25.96 0 25.96 Z"
              fill="#6DA9A8"
            />
            <path
              d="M0 1 L0 25.96 Q-1.82 25.96 -3.64 24.91 L-19.86 15.59 Q-23.5 13.5 -23.5 9.3 L-23.5 -8.3 Q-23.5 -10.4 -22.59 -11.97 Z"
              fill="#0B6B6B"
            />
          </g>
        </g>
      </g>
    </svg>
  );
}
