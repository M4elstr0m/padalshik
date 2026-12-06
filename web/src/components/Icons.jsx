const base = {
  width: 14,
  height: 14,
  viewBox: "0 0 16 16",
  fill: "none",
  stroke: "currentColor",
  strokeWidth: 1.5,
  strokeLinecap: "round",
  strokeLinejoin: "round",
  "aria-hidden": true,
};

export const Shield = (props) => (
  <svg {...base} {...props}>
    <path d="M8 1.5l5.5 2v4.2c0 3.1-2.3 5.3-5.5 6.8C4.8 13 2.5 10.8 2.5 7.7V3.5z" />
  </svg>
);

export const Search = (props) => (
  <svg {...base} {...props}>
    <circle cx="7" cy="7" r="4.5" />
    <path d="M10.5 10.5L14 14" />
  </svg>
);

export const External = (props) => (
  <svg {...base} {...props}>
    <path d="M9 2.5h4.5V7M13.5 2.5L7 9M12 9.5v3a1 1 0 0 1-1 1H3.5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h3" />
  </svg>
);

export const Close = (props) => (
  <svg {...base} {...props}>
    <path d="M3.5 3.5l9 9M12.5 3.5l-9 9" />
  </svg>
);
